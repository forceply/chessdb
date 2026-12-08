//! A standalone consumer and a deliberately small, single-threaded driver.
//! No native backend, filesystem, thread-safety, search or count required.
use chessdb::{
    GameId,
    query::{self as q, Eligibility, Fact},
    read::{
        Database, DatabaseDriver, DriverDescriptor, ReadRecord, RecordBrowse, RecordRead, Session,
        StoredLogicalCoverage,
    },
    record::{
        Cancel, Entity, Error, Game, Header, Line, PartialDate, Start,
        records::{PlayableRecord, RecordAttributes},
    },
};
use std::{collections::BTreeMap, rc::Rc};

const DRIVER: DriverDescriptor = DriverDescriptor::new("example.minimal", "memory");
struct Factory;
struct Store {
    records: Rc<[PlayableRecord]>,
    snapshot: q::Snapshot,
}
struct FixtureSession<'a>(&'a Store, &'a Cancel);
impl DatabaseDriver for Factory {
    type Source = Vec<PlayableRecord>;
    type Options = [u8; 16];
    type Database = Store;
    fn descriptor(&self) -> DriverDescriptor {
        DRIVER
    }
    fn open(
        &self,
        mut source: Self::Source,
        lineage: Self::Options,
        cancel: &Cancel,
    ) -> Result<Store, Error> {
        cancel.check()?;
        source.sort_by_key(|r| r.game.header.id);
        if source
            .windows(2)
            .any(|w| w[0].game.header.id == w[1].game.header.id)
            || source
                .iter()
                .any(|r| !Eligibility::Games.accepts(r.attributes.kind))
        {
            return Err(Error::Invalid("invalid fixture identities or kinds".into()));
        }
        Ok(Store {
            records: Rc::from(source),
            snapshot: q::Snapshot {
                source: lineage,
                generation: 0,
            },
        })
    }
}
impl Database for Store {
    type Error = Error;
    type Session<'a> = FixtureSession<'a>;
    fn read<T>(
        &self,
        cancel: &Cancel,
        f: impl FnOnce(&FixtureSession<'_>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        cancel.check()?;
        f(&FixtureSession(self, cancel))
    }
}
impl Session for FixtureSession<'_> {
    type Error = Error;
    fn profiles(&self) -> &[chessdb::profile::SupportedProfile] {
        use chessdb::profile::{Profile as P, SupportedProfile as S};
        const PROFILES: &[S] = &[
            S::experimental(P::RecordBrowse),
            S::experimental(P::RecordRead),
        ];
        PROFILES
    }
    fn driver(&self) -> DriverDescriptor {
        DRIVER
    }
    fn snapshot(&self) -> q::Snapshot {
        self.0.snapshot
    }
    fn consistency(&self) -> chessdb::read::Consistency {
        chessdb::read::Consistency::ImmutableSnapshot
    }
}
impl RecordBrowse for FixtureSession<'_> {
    fn supports_eligibility(&self, scope: Eligibility) -> bool {
        scope == Eligibility::Games
    }
    fn browse(&self, scope: Eligibility, request: &q::PageRequest) -> Result<q::Page, Error> {
        self.1.check()?;
        if !self.supports_eligibility(scope) || request.wants_total() {
            return Err(Error::Unsupported("scope or count"));
        }
        let query = q::Query::new(q::Expr::True).with_eligibility(scope);
        let boundary = request.validated_boundary(self.snapshot(), &query, None)?;
        let mut keys = Vec::new();
        // Seek directly into the ordered source, not a shared replay collector.
        let start = self
            .0
            .records
            .partition_point(|r| boundary.is_some_and(|k| r.game.header.id <= k.id()));
        for r in self.0.records[start..].iter().take(request.limit() + 1) {
            self.1.check()?;
            keys.push(q::SortKey::by_id(r.game.header.id));
        }
        let more = keys.len() > request.limit();
        keys.truncate(request.limit());
        Ok(request.finish_ordered(self.snapshot(), &query, None, &keys, more, None)?)
    }
}
impl RecordRead for FixtureSession<'_> {
    type Scratch = ();
    type Coverage = StoredLogicalCoverage;
    fn read_record(
        &self,
        id: GameId,
        _: &mut (),
    ) -> Result<ReadRecord<StoredLogicalCoverage>, Error> {
        self.1.check()?;
        let i = self
            .0
            .records
            .binary_search_by_key(&id, |r| r.game.header.id)
            .map_err(|_| Error::NotFound)?;
        Ok(ReadRecord {
            record: self.0.records[i].clone(),
            coverage: StoredLogicalCoverage,
            state: chessdb::lifecycle::RecordState::Active,
        })
    }
}
fn make_record(id: u64) -> PlayableRecord {
    let game = Game {
        header: Header {
            id: GameId(id),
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
            tags: BTreeMap::new(),
            mainline_plies: 0,
        },
        start: Start::Standard,
        line: Line::default(),
    };
    PlayableRecord {
        attributes: RecordAttributes::authored(&game).unwrap(),
        game,
    }
}
fn read_ids<D: Database>(db: &D, cancel: &Cancel) -> Result<Vec<GameId>, D::Error>
where
    for<'a> D::Session<'a>: RecordBrowse + RecordRead,
{
    db.read(cancel, |s| {
        let mut scratch = <D::Session<'_> as RecordRead>::Scratch::default();
        let mut request = q::PageRequest::new(1).unwrap();
        let mut ids = Vec::new();
        loop {
            let page = s.browse(Eligibility::Games, &request)?;
            for id in page.ids {
                assert_eq!(s.read_record(id, &mut scratch)?.record.game.header.id, id);
                ids.push(id);
            }
            match page.next {
                Some(cursor) => request = q::PageRequest::new(1).unwrap().after(cursor),
                None => return Ok(ids),
            }
        }
    })
}
// An application chooses a concrete source once per operation. This wrapper
// is not a ChessDB driver, and no virtual method is called per record.
// An empty remote catalogue can have no game storage whatsoever. This
// intentionally different concrete type shows that the generic consumer
// is monomorphized for both arms, not for two instances of the same driver.
struct EmptySource(q::Snapshot);
struct EmptySession<'a>(&'a EmptySource, &'a Cancel);
impl Database for EmptySource {
    type Error = Error;
    type Session<'a> = EmptySession<'a>;
    fn read<T>(
        &self,
        cancel: &Cancel,
        f: impl FnOnce(&EmptySession<'_>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        cancel.check()?;
        f(&EmptySession(self, cancel))
    }
}
impl Session for EmptySession<'_> {
    type Error = Error;
    fn profiles(&self) -> &[chessdb::profile::SupportedProfile] {
        use chessdb::profile::{Profile as P, SupportedProfile as S};
        const PROFILES: &[S] = &[
            S::experimental(P::RecordBrowse),
            S::experimental(P::RecordRead),
        ];
        PROFILES
    }
    fn driver(&self) -> DriverDescriptor {
        DriverDescriptor::new("example.minimal", "empty")
    }
    fn snapshot(&self) -> q::Snapshot {
        self.0.0
    }
    fn consistency(&self) -> chessdb::read::Consistency {
        chessdb::read::Consistency::ImmutableSnapshot
    }
}
impl RecordBrowse for EmptySession<'_> {
    fn supports_eligibility(&self, scope: Eligibility) -> bool {
        scope == Eligibility::Games
    }
    fn browse(&self, scope: Eligibility, request: &q::PageRequest) -> Result<q::Page, Error> {
        self.1.check()?;
        if !self.supports_eligibility(scope) || request.wants_total() {
            return Err(Error::Unsupported("scope or count"));
        }
        Ok(request.finish_ordered(
            self.snapshot(),
            &q::Query::new(q::Expr::True).with_eligibility(scope),
            None,
            &[],
            false,
            None,
        )?)
    }
}
impl RecordRead for EmptySession<'_> {
    type Scratch = ();
    type Coverage = StoredLogicalCoverage;
    fn read_record(
        &self,
        _: GameId,
        _: &mut (),
    ) -> Result<ReadRecord<StoredLogicalCoverage>, Error> {
        self.1.check()?;
        Err(Error::NotFound)
    }
}
enum Selected {
    Memory(Store),
    Empty(EmptySource),
}
impl Selected {
    fn ids(&self, cancel: &Cancel) -> Result<Vec<GameId>, Error> {
        match self {
            Self::Memory(s) => read_ids(s, cancel),
            Self::Empty(s) => read_ids(s, cancel),
        }
    }
}
fn main() -> Result<(), Box<dyn std::error::Error>> {
    let cancel = Cancel::default();
    let golden = [make_record(0), make_record(19), make_record(u64::MAX)];
    let store = Factory.open(golden.to_vec(), [1; 16], &cancel)?;
    chessdb_conformance::check_read(
        &store,
        &chessdb_conformance::GoldenRead {
            scope: Eligibility::Games,
            records: &golden,
            inventory: chessdb::annotation::Inventory::StoredLogical,
            missing: Some(GameId(1)),
            unsupported: Some(Eligibility::GuidingTexts),
        },
    )?;
    let selected = Selected::Memory(store);
    assert_eq!(
        selected.ids(&cancel)?,
        vec![GameId(0), GameId(19), GameId(u64::MAX)]
    );
    let empty = Selected::Empty(EmptySource(q::Snapshot {
        source: [2; 16],
        generation: 0,
    }));
    assert!(empty.ids(&cancel)?.is_empty());
    println!("minimal driver and generic consumer passed");
    Ok(())
}
