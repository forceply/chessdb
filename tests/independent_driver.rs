//! An independent in-memory engine; no concrete native backend dependency.
use chessdb::{
    GameId,
    query::{self as q, Eligibility, Fact, MetadataView, NumberField, TextField},
    read::{
        ClassifiedError, Consistency, DriverDescriptor, ErrorKind, ReadDatabase, ReadRecord,
        ReadSession, StoredLogicalCoverage,
    },
    record::{
        Cancel, Entity, Error, Game, GameResult, Header, Line, PartialDate, Start,
        records::{PlayableRecord, RecordAttributes},
    },
};
use std::collections::BTreeMap;

struct Independent {
    records: BTreeMap<GameId, PlayableRecord>,
    snapshot: q::Snapshot,
}
struct Session<'a>(&'a Independent, &'a Cancel);
struct IdOnly;
impl MetadataView for IdOnly {
    fn text(&self, _: TextField) -> Fact<&str> {
        Fact::Unsupported
    }
    fn number(&self, _: NumberField) -> Fact<u32> {
        Fact::Unsupported
    }
}
impl ReadSession for Session<'_> {
    type Error = Error;
    type Scratch = ();
    type Coverage = StoredLogicalCoverage;
    fn driver(&self) -> DriverDescriptor {
        DriverDescriptor::new("example.independent", "Independent")
    }
    fn snapshot(&self) -> q::Snapshot {
        self.0.snapshot
    }
    fn consistency(&self) -> Consistency {
        Consistency::ImmutableSnapshot
    }
    fn supports_eligibility(&self, scope: Eligibility) -> bool {
        matches!(
            scope,
            Eligibility::Games | Eligibility::GamesAndAnalysis | Eligibility::Analysis
        )
    }
    fn browse(&self, scope: Eligibility, request: &q::PageRequest) -> Result<q::Page, Error> {
        self.1.check()?;
        if !self.supports_eligibility(scope) {
            return Err(Error::Unsupported("record scope"));
        }
        let query = q::Query::new(q::Expr::True).with_eligibility(scope);
        let mut collector = q::PageCollector::new(self.snapshot(), &query, request)?;
        for (&id, record) in &self.0.records {
            self.1.check()?;
            if scope.accepts(record.attributes.kind) {
                collector.push(id, &IdOnly)?;
                if collector.ordered_id_complete() {
                    break;
                }
            }
        }
        Ok(collector.finish())
    }
    fn read_record(
        &self,
        id: GameId,
        _: &mut (),
    ) -> Result<ReadRecord<StoredLogicalCoverage>, Error> {
        self.1.check()?;
        Ok(ReadRecord {
            record: self.0.records.get(&id).ok_or(Error::NotFound)?.clone(),
            coverage: StoredLogicalCoverage,
        })
    }
}
impl ReadDatabase for Independent {
    type Error = Error;
    type Session<'a> = Session<'a>;
    fn read<T>(
        &self,
        cancel: &Cancel,
        operation: impl FnOnce(&Session<'_>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        cancel.check()?;
        operation(&Session(self, cancel))
    }
}
fn fixture() -> Independent {
    let records = [0, 19, u64::MAX]
        .into_iter()
        .map(|id| {
            let game = Game {
                header: Header {
                    id: GameId(id),
                    white: Entity::default(),
                    black: Entity::default(),
                    event: Entity::default(),
                    site: Entity::default(),
                    date: PartialDate::default(),
                    white_elo: None,
                    black_elo: None,
                    result: GameResult::Unknown,
                    eco: None,
                    round: None,
                    tags: BTreeMap::new(),
                    mainline_plies: 0,
                },
                start: Start::Standard,
                line: Line::default(),
            };
            let attributes = RecordAttributes::authored(&game).unwrap();
            (GameId(id), PlayableRecord { game, attributes })
        })
        .collect();
    Independent {
        records,
        snapshot: q::Snapshot {
            source: [7; 16],
            generation: 3,
        },
    }
}
fn browse_all<D: ReadDatabase>(db: &D) -> Result<Vec<GameId>, D::Error> {
    let cancel = Cancel::default();
    db.read(&cancel, |session| {
        let mut request = q::PageRequest::new(1).expect("valid page size");
        let mut scratch = <D::Session<'_> as ReadSession>::Scratch::default();
        let mut ids = Vec::new();
        loop {
            let page = session.browse(Eligibility::Games, &request)?;
            assert!(page.exact_total.is_none());
            for id in page.ids {
                let r = session.read_record(id, &mut scratch)?;
                assert_eq!(r.record.game.header.id, id);
                ids.push(id);
            }
            match page.next {
                Some(c) => request = q::PageRequest::new(1).unwrap().after(c),
                None => return Ok(ids),
            }
        }
    })
}
#[test]
fn generic_minimal_driver_uses_sparse_ids_and_count_free_pages() {
    let db = fixture();
    assert_eq!(
        browse_all(&db).unwrap(),
        [GameId(0), GameId(19), GameId(u64::MAX)]
    );
    let c = Cancel::default();
    db.read(&c, |s| {
        assert_eq!(
            s.browse(Eligibility::Games, &q::PageRequest::count_only())?
                .exact_total,
            Some(3)
        );
        assert_eq!(
            s.browse(Eligibility::Analysis, &q::PageRequest::count_only())?
                .exact_total,
            Some(0)
        );
        assert_eq!(
            s.browse(Eligibility::GuidingTexts, &q::PageRequest::new(1).unwrap())
                .unwrap_err()
                .kind(),
            ErrorKind::Unsupported
        );
        assert_eq!(
            s.read_record(GameId(1), &mut ()).unwrap_err().kind(),
            ErrorKind::Missing
        );
        c.cancel();
        assert_eq!(
            s.browse(Eligibility::Games, &q::PageRequest::count_only())
                .unwrap_err()
                .kind(),
            ErrorKind::Cancelled
        );
        assert_eq!(
            s.read_record(GameId(0), &mut ()).unwrap_err().kind(),
            ErrorKind::Cancelled
        );
        Ok(())
    })
    .unwrap();
}
#[test]
fn cursor_is_bound_to_snapshot_and_scope() {
    let db = fixture();
    let c = Cancel::default();
    let cursor = db
        .read(&c, |s| {
            Ok(
                s.browse(Eligibility::Games, &q::PageRequest::new(1).unwrap())?
                    .next
                    .unwrap(),
            )
        })
        .unwrap();
    let request = q::PageRequest::new(1).unwrap().after(cursor);
    db.read(&c, |s| {
        assert_eq!(
            s.browse(Eligibility::Analysis, &request)
                .unwrap_err()
                .kind(),
            ErrorKind::CursorQueryMismatch
        );
        Ok(())
    })
    .unwrap();
    let mut changed = fixture();
    changed.snapshot.generation += 1;
    changed
        .read(&c, |s| {
            assert_eq!(
                s.browse(Eligibility::Games, &request).unwrap_err().kind(),
                ErrorKind::StaleCursor
            );
            Ok(())
        })
        .unwrap();
}

#[test]
fn public_conformance_kit_accepts_sparse_independent_driver() {
    let db = fixture();
    let expected: Vec<_> = db.records.values().cloned().collect();
    chessdb::conformance::check_read(
        &db,
        &chessdb::conformance::GoldenRead {
            scope: Eligibility::Games,
            records: &expected,
            inventory: chessdb::annotation::Inventory::StoredLogical,
            missing: Some(GameId(1)),
            unsupported: Some(Eligibility::GuidingTexts),
        },
    )
    .unwrap();
}
