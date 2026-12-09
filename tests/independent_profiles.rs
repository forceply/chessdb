//! Independently usable profile proof. No owned-record, browse or error
//! conversion stubs; no executor needed for either driver.
use chessdb::{
    BorrowedHeader, BorrowedMainline, GameId, MainlineView, VariationLine,
    metadata::{Fact, MetadataView, NumberField, TextField},
    query::{self as q, ExactPosition, OpeningStatistics as Stats, Query, Snapshot},
    read::{
        ClassifiedError, Consistency, Database, DriverDescriptor, ErrorKind, OpeningStatistics,
        Session,
    },
    record::Cancel,
};
#[derive(Debug)]
struct NativeFailure;
impl std::fmt::Display for NativeFailure {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("native failure")
    }
}
impl std::error::Error for NativeFailure {}
impl ClassifiedError for NativeFailure {
    fn kind(&self) -> ErrorKind {
        ErrorKind::Cancelled
    }
}
const SNAP: Snapshot = Snapshot {
    source: [9; 16],
    generation: 1,
};
struct Aggregate;
struct AggregateSession<'a>(&'a Cancel);
impl Session for AggregateSession<'_> {
    type Error = NativeFailure;
    fn driver(&self) -> DriverDescriptor {
        DriverDescriptor::new("example.aggregate", "aggregate")
    }
    fn snapshot(&self) -> Snapshot {
        SNAP
    }
    fn consistency(&self) -> Consistency {
        Consistency::ImmutableSnapshot
    }
    fn profiles(&self) -> &[chessdb::profile::SupportedProfile] {
        const P: &[chessdb::profile::SupportedProfile] =
            &[chessdb::profile::SupportedProfile::experimental(
                chessdb::profile::Profile::OpeningStatistics,
            )];
        P
    }
}
impl Database for Aggregate {
    type Error = NativeFailure;
    type Session<'a> = AggregateSession<'a>;
    fn read<T>(
        &self,
        cancel: &Cancel,
        op: impl FnOnce(&Self::Session<'_>) -> Result<T, Self::Error>,
    ) -> Result<T, Self::Error> {
        cancel.check().map_err(|_| NativeFailure)?;
        op(&AggregateSession(cancel))
    }
}
impl OpeningStatistics for AggregateSession<'_> {
    fn opening_statistics(&self, q: &Query, target: &ExactPosition) -> Result<Stats, Self::Error> {
        self.0.check().map_err(|_| NativeFailure)?;
        Ok(Stats {
            snapshot: SNAP,
            selection: q.clone().with_sort(q::Sort::Id),
            target: target.clone(),
            continuations: Default::default(),
            total: 0,
        })
    }
}
#[test]
fn aggregate_only_session_requires_no_record_profiles() {
    let c = Cancel::default();
    let target = ExactPosition::from_board(&gigachess::Board::startpos());
    let q = Query::new(q::Expr::True);
    Aggregate
        .read(&c, |s| {
            assert_eq!(s.profiles().len(), 1);
            assert_eq!(s.opening_statistics(&q, &target)?.total, 0);
            c.cancel();
            assert!(s.opening_statistics(&q, &target).is_err());
            Ok(())
        })
        .unwrap();
}
struct BorrowedOnly<'a>(&'a str);
impl Session for BorrowedOnly<'_> {
    type Error = NativeFailure;
    fn driver(&self) -> DriverDescriptor {
        DriverDescriptor::new("example.borrow", "borrow")
    }
    fn snapshot(&self) -> Snapshot {
        SNAP
    }
    fn consistency(&self) -> Consistency {
        Consistency::ImmutableByContract
    }
}
struct View<'a>(&'a str);
impl MetadataView for View<'_> {
    fn text(&self, f: TextField) -> Fact<&str> {
        if f == TextField::White {
            Fact::Value(self.0)
        } else {
            Fact::Unsupported
        }
    }
    fn number(&self, _: NumberField) -> Fact<u32> {
        Fact::Unsupported
    }
}
impl BorrowedHeader for BorrowedOnly<'_> {
    type Header<'a>
        = View<'a>
    where
        Self: 'a;
    fn borrowed_header(&self, _: GameId) -> Result<Self::Header<'_>, Self::Error> {
        Ok(View(self.0))
    }
}
struct Mainline<'a>(&'a [u16]);
impl MainlineView for Mainline<'_> {
    fn start(&self) -> chessdb::record::Result<gigachess::Board> {
        Ok(gigachess::Board::startpos())
    }
    fn moves(&self) -> VariationLine<'_> {
        VariationLine::from_words(self.0)
    }
}
impl BorrowedMainline for BorrowedOnly<'_> {
    type Scratch = Vec<u16>;
    type Mainline<'a>
        = Mainline<'a>
    where
        Self: 'a;
    fn borrowed_mainline<'a>(
        &'a self,
        _: GameId,
        scratch: &'a mut Vec<u16>,
    ) -> Result<Self::Mainline<'a>, Self::Error> {
        scratch.clear();
        scratch.push(
            gigachess::Move::new(
                gigachess::Square::from_alg("e2").unwrap(),
                gigachess::Square::from_alg("e4").unwrap(),
                None,
            )
            .word(),
        );
        Ok(Mainline(scratch))
    }
}
fn read_name<S: BorrowedHeader>(s: &S) -> Result<String, S::Error> {
    let h = s.borrowed_header(GameId(0))?;
    match h.text(TextField::White) {
        Fact::Value(v) => Ok(v.to_owned()),
        _ => panic!("expected name"),
    }
}
fn read_plies<S: BorrowedMainline>(s: &S) -> Result<usize, S::Error> {
    let mut scratch = S::Scratch::default();
    let line = s.borrowed_mainline(GameId(0), &mut scratch)?;
    assert!(line.start().is_ok());
    Ok(line.moves().len())
}
#[test]
fn generic_borrowed_access_has_actual_metadata_and_mainline_bounds() {
    let name = String::from("Player");
    let s = BorrowedOnly(&name);
    assert_eq!(read_name(&s).unwrap(), "Player");
    assert_eq!(read_plies(&s).unwrap(), 1);
}

#[test]
fn independent_variation_visitor_retains_destination_error() {
    use chessdb::{BorrowedVariations, read::VisitError};
    #[derive(Debug, PartialEq, Eq)]
    struct Destination(u32);
    impl BorrowedVariations for AggregateSession<'_> {
        type Scratch = ();
        fn visit_variations<V>(
            &self,
            id: GameId,
            _: &mut (),
            mut visit: impl FnMut(&[u32], VariationLine<'_>) -> Result<(), V>,
        ) -> Result<(), VisitError<Self::Error, V>> {
            if id != GameId(1) {
                return Err(VisitError::Driver(NativeFailure));
            }
            for n in 0..3 {
                self.0
                    .check()
                    .map_err(|_| VisitError::Driver(NativeFailure))?;
                visit(&[0, n], VariationLine::from_words(&[12, 34]))
                    .map_err(VisitError::Visitor)?;
            }
            Ok(())
        }
    }
    let cancel = Cancel::default();
    let session = AggregateSession(&cancel);
    let mut seen = Vec::new();
    let err = session.visit_variations(GameId(1), &mut (), |path, line| {
        assert_eq!(line.moves().collect::<Vec<_>>(), [12, 34]);
        seen.push(path[1]);
        if path[1] == 1 {
            Err(Destination(81))
        } else {
            Ok(())
        }
    });
    assert_eq!(seen, [0, 1]);
    assert!(matches!(err, Err(VisitError::Visitor(Destination(81)))));
    assert!(matches!(
        session.visit_variations(GameId(9), &mut (), |_, _| Ok::<_, Destination>(())),
        Err(VisitError::Driver(NativeFailure))
    ));
}
