use chessdb::{
    GameId,
    lifecycle::RecordState,
    metadata::{BorrowedProvenance, *},
    query::{Eligibility, Snapshot},
    read::{
        ClassifiedError, Consistency, DriverDescriptor, ErrorKind, ReadRecord, RecordCatalogue,
        RecordStream, Session, StoredLogicalCoverage, VisitError,
    },
    record::{
        Entity, Game, Header, Line, Start,
        records::{PlayableRecord, RecordAttributes},
    },
};
const SNAP: Snapshot = Snapshot {
    source: [7; 16],
    generation: 2,
};
static SCHEMA: ProvenanceSchema = ProvenanceSchema::new("forceply.example", "source", 1);
#[derive(Debug, PartialEq, Eq)]
struct SourceError;
impl std::fmt::Display for SourceError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("source")
    }
}
impl std::error::Error for SourceError {}
impl ClassifiedError for SourceError {
    fn kind(&self) -> ErrorKind {
        ErrorKind::Corrupt
    }
}
#[derive(Debug, PartialEq, Eq)]
struct DestinationError(GameId);
fn record(id: GameId) -> PlayableRecord {
    let game = Game {
        header: Header {
            id,
            white: Entity::default(),
            black: Entity::default(),
            event: Entity::default(),
            site: Entity::default(),
            date: PartialDate::default(),
            white_elo: Fact::Missing,
            black_elo: Fact::Missing,
            result: Fact::Missing,
            eco: None,
            round: None,
            tags: Default::default(),
            mainline_plies: 0,
        },
        start: Start::Standard,
        line: Line::default(),
    };
    let attributes = RecordAttributes::authored(&game).unwrap();
    PlayableRecord { game, attributes }
}
struct Reader(bool);
impl Session for Reader {
    type Error = SourceError;
    fn driver(&self) -> DriverDescriptor {
        DriverDescriptor::new("example.transfer", "transfer")
    }
    fn snapshot(&self) -> Snapshot {
        SNAP
    }
    fn consistency(&self) -> Consistency {
        Consistency::ImmutableByContract
    }
}
impl RecordStream for Reader {
    type Coverage = StoredLogicalCoverage;
    fn stream_records<V>(
        &self,
        scope: Eligibility,
        mut visit: impl FnMut(ReadRecord<Self::Coverage>) -> Result<(), V>,
    ) -> Result<RecordCatalogue, VisitError<SourceError, V>> {
        if scope != Eligibility::Games {
            return Err(VisitError::Request(chessdb::record::Error::Unsupported(
                "record scope",
            )));
        }
        let mut cat = RecordCatalogue::default();
        for id in [GameId(0), GameId(19), GameId(u64::MAX)] {
            if self.0 && id == GameId(19) {
                return Err(VisitError::Driver(SourceError));
            }
            let record = record(id);
            cat.observe(record.attributes.kind)
                .map_err(VisitError::Request)?;
            visit(ReadRecord {
                record,
                coverage: StoredLogicalCoverage,
                state: RecordState::Active,
            })
            .map_err(VisitError::Visitor)?;
            cat.delivered().map_err(VisitError::Request)?;
        }
        Ok(cat)
    }
}
#[test]
fn typed_stream_stops_on_destination_failure_and_preserves_prefix() {
    let mut ids = vec![];
    let err = Reader(false).stream_records(Eligibility::Games, |r| {
        let id = r.record.game.header.id;
        if id == GameId(19) {
            return Err(DestinationError(id));
        }
        ids.push(id);
        Ok(())
    });
    assert!(matches!(
        err,
        Err(VisitError::Visitor(DestinationError(GameId(19))))
    ));
    assert_eq!(ids, [GameId(0)]);
    ids.clear();
    let err = Reader(true).stream_records(Eligibility::Games, |r| {
        ids.push(r.record.game.header.id);
        Ok::<_, DestinationError>(())
    });
    assert!(matches!(err, Err(VisitError::Driver(SourceError))));
    assert_eq!(ids, [GameId(0)]);
    let ok = Reader(false)
        .stream_records(Eligibility::Games, |_| Ok::<_, DestinationError>(()))
        .unwrap();
    assert_eq!(ok.selected, 3);
}
#[test]
fn borrowed_provenance_preserves_origin_and_destination_error() {
    let mut record = record(GameId(19));
    record.attributes.provenance = Some(
        SourceProvenance::from_static(&SCHEMA, Some(GameId(0)), &[9; 47])
            .unwrap()
            .with_origin(SNAP),
    );
    let mut extra = AdditionalMetadata::default();
    extra.details_mut().provenance.push(
        SourceProvenance::from_static(&SCHEMA, Some(GameId(19)), &[8; 46])
            .unwrap()
            .with_origin(SNAP),
    );
    record.attributes.additional = Some(Box::new(extra));
    let mut delivered = 0;
    let result = record.visit_provenance(|p| {
        assert_eq!(p.origin, Some(SNAP));
        if delivered == 0 {
            assert_eq!(p.source_record, Some(GameId(0)));
            assert_eq!(p.bytes, &[9; 47]);
        }
        delivered += 1;
        Err(DestinationError(GameId(0)))
    });
    assert!(matches!(
        result,
        Err(VisitError::Visitor(DestinationError(GameId(0))))
    ));
    assert_eq!(delivered, 1);
}
