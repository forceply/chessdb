use chessdb::{
    GameId,
    header::{Demand, HeaderReader, Origin, Projection, Request, Value, VisitError, Visitor},
    metadata::{Fact, Field, MetadataView, NumberField, TextField},
    query::Snapshot,
    read::{ClassifiedError, Consistency, DriverDescriptor, ErrorKind, Session},
};
#[derive(Debug, PartialEq, Eq)]
struct NativeFailure;
impl std::fmt::Display for NativeFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("native failure")
    }
}
impl std::error::Error for NativeFailure {}
impl ClassifiedError for NativeFailure {
    fn kind(&self) -> ErrorKind {
        ErrorKind::Missing
    }
}
struct Reader;
impl Session for Reader {
    type Error = NativeFailure;
    fn driver(&self) -> DriverDescriptor {
        DriverDescriptor::new("example.header", "header")
    }
    fn snapshot(&self) -> Snapshot {
        Snapshot {
            source: [1; 16],
            generation: 1,
        }
    }
    fn consistency(&self) -> Consistency {
        Consistency::ImmutableByContract
    }
}
struct View;
impl MetadataView for View {
    fn text(&self, f: TextField) -> Fact<&str> {
        assert_eq!(f, TextField::White);
        Fact::Value("native")
    }
    fn number(&self, f: NumberField) -> Fact<u32> {
        assert_eq!(f, NumberField::MainlinePlies);
        Fact::Value(8)
    }
}
impl HeaderReader for Reader {
    fn field_origin(&self, f: Field) -> Option<Origin> {
        match f {
            Field::Text(TextField::White) => Some(Origin::Indexed),
            Field::Number(NumberField::MainlinePlies) => Some(Origin::BodyDerived),
            _ => None,
        }
    }
    fn max_header_batch(&self) -> std::num::NonZeroUsize {
        3.try_into().unwrap()
    }
    fn visit_headers<V: Visitor>(
        &self,
        r: Request<'_>,
        v: &mut V,
    ) -> Result<(), VisitError<NativeFailure, V::Error>> {
        r.validate(self).map_err(VisitError::Request)?;
        for &id in r.ids {
            if id == GameId(42) {
                return Err(VisitError::Driver(NativeFailure));
            }
            v.header(id, Projection::new(r.fields, &View))
                .map_err(VisitError::Visitor)?;
        }
        Ok(())
    }
}
#[derive(Default)]
struct Sink {
    ids: Vec<GameId>,
    stop: Option<GameId>,
}
#[derive(Debug, PartialEq, Eq)]
struct SinkError(GameId);
impl Visitor for Sink {
    type Error = SinkError;
    fn header<V: MetadataView>(
        &mut self,
        id: GameId,
        v: Projection<'_, V>,
    ) -> Result<(), SinkError> {
        if self.stop == Some(id) {
            return Err(SinkError(id));
        }
        assert_eq!(v.get(Field::Text(TextField::Black)), None);
        if v.fields().contains(&Field::Text(TextField::White)) {
            assert_eq!(
                v.get(Field::Text(TextField::White)),
                Some(Value::Text(Fact::Value("native")))
            );
        }
        if v.fields()
            .contains(&Field::Number(NumberField::MainlinePlies))
        {
            assert_eq!(
                v.get(Field::Number(NumberField::MainlinePlies)),
                Some(Value::Number(Fact::Value(8)))
            );
        }
        self.ids.push(id);
        Ok(())
    }
}
#[test]
fn explicit_body_demand_and_entire_batch_preflight() {
    let r = Reader;
    let mut sink = Sink::default();
    let ids = [GameId(19), GameId(0), GameId(19)];
    let fields = [
        Field::Text(TextField::White),
        Field::Number(NumberField::MainlinePlies),
    ];
    let req = Request::indexed(&ids, &fields);
    assert!(matches!(
        r.visit_headers(req, &mut sink),
        Err(VisitError::Request(_))
    ));
    assert!(sink.ids.is_empty());
    r.visit_headers(
        Request {
            demand: Demand::AllowBodyDerived,
            ..req
        },
        &mut sink,
    )
    .unwrap();
    assert_eq!(sink.ids, ids);
    let mut sink = Sink::default();
    let unsupported = [Field::Text(TextField::White), Field::Score];
    assert!(matches!(
        r.visit_headers(
            Request {
                fields: &unsupported,
                demand: Demand::AllowBodyDerived,
                ..req
            },
            &mut sink
        ),
        Err(VisitError::Request(_))
    ));
    assert!(sink.ids.is_empty());
    assert!(matches!(
        r.visit_headers(Request::indexed(&[GameId(0); 4], &fields[..1]), &mut sink),
        Err(VisitError::Request(_))
    ));
    assert!(sink.ids.is_empty());
}
#[test]
fn native_and_caller_errors_are_independent() {
    let r = Reader;
    let ids = [GameId(0), GameId(19), GameId(42)];
    let fields = [Field::Text(TextField::White)];
    let mut sink = Sink {
        stop: Some(GameId(19)),
        ..Default::default()
    };
    assert!(matches!(
        r.visit_headers(Request::indexed(&ids, &fields), &mut sink),
        Err(VisitError::Visitor(SinkError(GameId(19))))
    ));
    assert_eq!(sink.ids, [GameId(0)]);
    let mut sink = Sink::default();
    assert!(matches!(
        r.visit_headers(Request::indexed(&ids, &fields), &mut sink),
        Err(VisitError::Driver(NativeFailure))
    ));
    assert_eq!(sink.ids, [GameId(0), GameId(19)]);
}
