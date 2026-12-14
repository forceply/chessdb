//! An independent in-memory engine; no concrete native backend dependency.
use chessdb::{
    GameId,
    query::{self as q, Eligibility, Fact, MetadataView, NumberField, TextField},
    read::{
        ClassifiedError, Consistency, Database, DriverDescriptor, ErrorKind, ReadRecord,
        RecordBrowse, RecordRead, Session, StoredLogicalCoverage,
    },
    record::{
        Cancel, Entity, Error, Game, Header, Line, PartialDate, Start,
        records::{PlayableRecord, RecordAttributes},
    },
};
use std::collections::BTreeMap;

struct Independent {
    records: BTreeMap<GameId, PlayableRecord>,
    deleted: std::collections::BTreeSet<GameId>,
    snapshot: q::Snapshot,
    reject_cancelled_read_exit: bool,
    bad_cancel_operation: Option<&'static str>,
}
struct FixtureSession<'a>(&'a Independent, &'a Cancel);
struct IdOnly;
impl MetadataView for IdOnly {
    fn text(&self, _: TextField) -> Fact<&str> {
        Fact::Unsupported
    }
    fn number(&self, _: NumberField) -> Fact<u32> {
        Fact::Unsupported
    }
}
impl Session for FixtureSession<'_> {
    type Error = Error;
    fn profiles(&self) -> &[chessdb::profile::SupportedProfile] {
        use chessdb::profile::{Profile as P, SupportedProfile as S};
        const PROFILES: &[S] = &[
            S::experimental(P::RecordBrowse),
            S::experimental(P::RecordRead),
            S::experimental(P::LifecycleRead),
            S::experimental(P::OpeningStatistics),
            S::experimental(P::OpeningRows),
            S::experimental(P::OpeningCount),
            S::experimental(P::PreparedOpeningExplorer),
        ];
        PROFILES
    }
    fn driver(&self) -> DriverDescriptor {
        DriverDescriptor::new("example.independent", "Independent")
    }
    fn snapshot(&self) -> q::Snapshot {
        self.0.snapshot
    }
    fn consistency(&self) -> Consistency {
        Consistency::ImmutableSnapshot
    }
}
impl RecordBrowse for FixtureSession<'_> {
    fn supports_browse_count(&self, scope: Eligibility) -> bool {
        self.supports_eligibility(scope)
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
        let mut collector =
            chessdb_exec::query::PageCollector::new(self.snapshot(), &query, request)?;
        for (&id, record) in &self.0.records {
            self.1.check()?;
            if scope.accepts(record.attributes.kind) && !self.0.deleted.contains(&id) {
                collector.push(id, &IdOnly)?;
                if collector.ordered_id_complete() {
                    break;
                }
            }
        }
        Ok(collector.finish()?)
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
        if self.0.deleted.contains(&id) {
            return Err(Error::NotFound);
        }
        Ok(ReadRecord {
            record: self.0.records.get(&id).ok_or(Error::NotFound)?.clone(),
            coverage: StoredLogicalCoverage,
            state: chessdb::lifecycle::RecordState::Active,
        })
    }
}
impl Database for Independent {
    type Error = Error;
    type Session<'a> = FixtureSession<'a>;
    fn read<T>(
        &self,
        cancel: &Cancel,
        operation: impl FnOnce(&FixtureSession<'_>) -> Result<T, Error>,
    ) -> Result<T, Error> {
        cancel.check()?;
        let result = operation(&FixtureSession(self, cancel));
        if self.reject_cancelled_read_exit {
            cancel.check()?;
        }
        result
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
            let attributes = RecordAttributes::authored(&game).unwrap();
            (GameId(id), PlayableRecord { game, attributes })
        })
        .collect();
    Independent {
        records,
        deleted: Default::default(),
        snapshot: q::Snapshot {
            source: [7; 16],
            generation: 3,
        },
        reject_cancelled_read_exit: false,
        bad_cancel_operation: None,
    }
}
fn browse_all<D: Database>(db: &D) -> Result<Vec<GameId>, D::Error>
where
    for<'a> D::Session<'a>: RecordBrowse + RecordRead,
{
    let cancel = Cancel::default();
    db.read(&cancel, |session| {
        let mut request = q::PageRequest::new(1).expect("valid page size");
        let mut scratch = <D::Session<'_> as RecordRead>::Scratch::default();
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
    chessdb_conformance::check_read(
        &db,
        &chessdb_conformance::GoldenRead {
            scope: Eligibility::Games,
            records: &expected,
            inventory: chessdb::annotation::Inventory::StoredLogical,
            missing: Some(GameId(1)),
            unsupported: Some(Eligibility::GuidingTexts),
        },
    )
    .unwrap();
}

// The independent engine can opt into exploration without implementing the
// advanced query or writer profiles. This simple reference deliberately scans.
struct ExplorerCaps;
impl q::Capabilities for ExplorerCaps {
    fn field(&self, f: q::Field) -> bool {
        matches!(f, q::Field::Score | q::Field::Rating(_, q::RatingKind::ELO))
    }
    fn eligibility(&self, scope: Eligibility) -> bool {
        scope == Eligibility::Games
    }
    fn sort(&self, sort: q::Sort) -> bool {
        matches!(
            sort,
            q::Sort::Id
                | q::Sort::WhiteEloDescending
                | q::Sort::BlackEloDescending
                | q::Sort::StrongestDescending
        )
    }
    fn projection(&self, p: q::Projection) -> bool {
        p == q::Projection::Ids
    }
}
struct GameFacts<'a>(&'a Game);
impl MetadataView for GameFacts<'_> {
    fn text(&self, _: TextField) -> Fact<&str> {
        Fact::Unsupported
    }
    fn number(&self, _: NumberField) -> Fact<u32> {
        Fact::Unsupported
    }
    fn rating(&self, side: q::PlayerSide, kind: q::RatingKind) -> Fact<u32> {
        if kind != q::RatingKind::ELO {
            return Fact::Unsupported;
        }
        match side {
            q::PlayerSide::White => self.0.header.white_elo,
            q::PlayerSide::Black => self.0.header.black_elo,
        }
    }
    fn score(&self) -> Fact<q::Score> {
        self.0.header.result
    }
}
impl FixtureSession<'_> {
    fn explore(
        &self,
        query: &q::Query,
        target: &q::ExactPosition,
        request: &q::PageRequest,
        mode: chessdb_exec::query::ExplorerOutput,
    ) -> Result<chessdb_exec::query::ExplorerPage, Error> {
        self.1.check()?;
        q::validate_capabilities(query, &ExplorerCaps)?;
        if !matches!(query.expression(), q::Expr::True) {
            return Err(Error::Unsupported("independent opening selection"));
        }
        let mut ranked =
            chessdb_exec::query::RankedPage::new(self.snapshot(), query, request, Some(target))?;
        let mut continuations: BTreeMap<Option<u16>, q::ExplorerStats> = BTreeMap::new();
        let mut total = 0u64;
        for (&id, record) in &self.0.records {
            self.1.check()?;
            let game = &record.game;
            let facts = GameFacts(game);
            if self.0.deleted.contains(&id) || !query.eligibility().accepts(record.attributes.kind)
            {
                continue;
            }
            let mut board = game.start.board()?;
            for ply in 0..=game.line.moves.len() {
                self.1.check()?;
                let next = game.line.moves.get(ply).map(|node| node.word);
                if target.holds(&board) {
                    total += 1;
                    if mode != chessdb_exec::query::ExplorerOutput::Rows {
                        continuations.entry(next).or_default().observe(&facts)?;
                    }
                    if mode != chessdb_exec::query::ExplorerOutput::Statistics {
                        ranked.push(
                            id,
                            &facts,
                            q::ExplorerRow {
                                id,
                                ply: u32::try_from(ply).map_err(|_| Error::ResourceLimit)?,
                                next,
                            },
                        )?;
                    }
                    break;
                }
                if let Some(word) = next {
                    board
                        .play_checkered(gigachess::Move::from_word(word))
                        .map_err(|_| Error::Corrupt("independent illegal move".into()))?;
                }
            }
            if mode == chessdb_exec::query::ExplorerOutput::Rows && ranked.ordered_id_complete() {
                break;
            }
        }
        let (page, rows) = ranked.finish()?;
        Ok(chessdb_exec::query::ExplorerPage {
            snapshot: self.snapshot(),
            total,
            continuations,
            page,
            rows,
        })
    }
}
impl chessdb::read::OpeningStatistics for FixtureSession<'_> {
    fn opening_statistics(
        &self,
        query: &q::Query,
        target: &q::ExactPosition,
    ) -> Result<q::OpeningStatistics, Error> {
        let selection = query.clone().with_sort(q::Sort::Id);
        Ok(self
            .explore(
                &selection,
                target,
                &q::PageRequest::new(1)?,
                chessdb_exec::query::ExplorerOutput::Statistics,
            )?
            .into_statistics(&selection, target))
    }
}
impl chessdb::read::OpeningCount for FixtureSession<'_> {
    fn opening_count(&self, query: &q::Query, target: &q::ExactPosition) -> Result<u64, Error> {
        Ok(self
            .explore(
                &query.clone().with_sort(q::Sort::Id),
                target,
                &q::PageRequest::count_only(),
                chessdb_exec::query::ExplorerOutput::Rows,
            )?
            .total)
    }
}
impl chessdb::read::OpeningRows for FixtureSession<'_> {
    fn opening_rows(
        &self,
        query: &q::Query,
        target: &q::ExactPosition,
        request: &q::PageRequest,
    ) -> Result<q::OpeningRows, Error> {
        Ok(self
            .explore(
                query,
                target,
                request,
                chessdb_exec::query::ExplorerOutput::Rows,
            )?
            .into_rows())
    }
}
impl chessdb::read::PreparedOpeningExplorer for FixtureSession<'_> {
    type Prepared = chessdb_exec::query::PreparedOpeningRows;

    fn prepare_opening(
        &self,
        query: &q::Query,
        target: &q::ExactPosition,
        limits: chessdb::read::OpeningPreparationLimits,
    ) -> Result<Self::Prepared, Error> {
        if self.0.bad_cancel_operation == Some("prepare") && self.1.check().is_err() {
            return Err(Error::Unsupported("injected cancellation fault"));
        }
        self.1.check()?;
        let selection = query.clone().with_sort(q::Sort::Id);
        q::validate_capabilities(&selection, &ExplorerCaps)?;
        if !matches!(selection.expression(), q::Expr::True) {
            return Err(Error::Unsupported("independent opening selection"));
        }
        let mut builder = chessdb_exec::query::PreparedOpeningRowsBuilder::new(
            self.snapshot(),
            &selection,
            target,
            limits,
        )?;
        for (&id, record) in &self.0.records {
            self.1.check()?;
            if self.0.deleted.contains(&id)
                || !selection.eligibility().accepts(record.attributes.kind)
            {
                continue;
            }
            let game = &record.game;
            let mut board = game.start.board()?;
            for ply in 0..=game.line.moves.len() {
                self.1.check()?;
                let next = game.line.moves.get(ply).map(|node| node.word);
                if target.holds(&board) {
                    builder.push(q::ExplorerRow {
                        id,
                        ply: u32::try_from(ply).map_err(|_| Error::ResourceLimit)?,
                        next,
                    })?;
                    break;
                }
                if let Some(word) = next {
                    board
                        .play_fast(gigachess::Move::from_word(word))
                        .map_err(|_| Error::Corrupt("independent illegal move".into()))?;
                }
            }
        }
        Ok(builder.finish())
    }

    fn prepared_opening_count(&self, prepared: &Self::Prepared) -> Result<u64, Error> {
        if self.0.bad_cancel_operation == Some("count") && self.1.check().is_err() {
            return Ok(0);
        }
        self.1.check()?;
        let cancelled = || self.1.check().is_err();
        Ok(prepared.count(self.snapshot(), q::Cancellation(Some(&cancelled)))?)
    }

    fn prepared_opening_statistics(
        &self,
        prepared: &Self::Prepared,
    ) -> Result<q::OpeningStatistics, Error> {
        if self.0.bad_cancel_operation == Some("statistics") && self.1.check().is_err() {
            return Err(Error::Unsupported("injected cancellation fault"));
        }
        self.1.check()?;
        let cancelled = || self.1.check().is_err();
        Ok(prepared.statistics(
            self.snapshot(),
            &ExplorerCaps,
            q::Cancellation(Some(&cancelled)),
            |id, stats| {
                let record = self
                    .0
                    .records
                    .get(&id)
                    .ok_or(q::QueryError::Backend("missing prepared record"))?;
                stats.observe(&GameFacts(&record.game))
            },
        )?)
    }

    fn prepared_opening_rows(
        &self,
        prepared: &Self::Prepared,
        query: &q::Query,
        target: &q::ExactPosition,
        request: &q::PageRequest,
    ) -> Result<q::OpeningRows, Error> {
        if self.0.bad_cancel_operation == Some("rows") && self.1.check().is_err() {
            return Err(Error::Unsupported("injected cancellation fault"));
        }
        self.1.check()?;
        let cancelled = || self.1.check().is_err();
        Ok(prepared.rows(
            self.snapshot(),
            query,
            target,
            request,
            &ExplorerCaps,
            q::Cancellation(Some(&cancelled)),
            |id, sort| {
                let record = self
                    .0
                    .records
                    .get(&id)
                    .ok_or(q::QueryError::Backend("missing prepared record"))?;
                sort.key(id, &GameFacts(&record.game))
            },
        )?)
    }
}
#[test]
fn optional_opening_profile_with_independent_golden() {
    use chessdb_conformance::{GoldenOpening, check_opening};
    let mut db = fixture();
    let board = gigachess::Board::startpos();
    let e4 = board
        .legal_moves()
        .iter()
        .find(|m| (m.from().index() as u8) == 12 && (m.to().index() as u8) == 28)
        .unwrap()
        .word();
    let record = db.records.get_mut(&GameId(19)).unwrap();
    record.game.header.result = Fact::Value(q::Score::WhiteWin);
    record.game.header.white_elo = Fact::Value(2100);
    record.game.header.mainline_plies = 1;
    record.game.line.moves.push(chessdb::record::Node {
        word: e4,
        annotation: chessdb::record::Annotation {
            before: vec![],
            after: vec![],
            nags: vec![],
        },
        alternatives: vec![],
    });
    record.attributes = RecordAttributes::authored(&record.game).unwrap();

    let query = q::Query::new(q::Expr::True);
    let target = q::ExactPosition::from_board(&board);
    let rows = [
        q::ExplorerRow {
            id: GameId(0),
            ply: 0,
            next: None,
        },
        q::ExplorerRow {
            id: GameId(19),
            ply: 0,
            next: Some(e4),
        },
        q::ExplorerRow {
            id: GameId(u64::MAX),
            ply: 0,
            next: None,
        },
    ];
    let mut continuations = BTreeMap::from([
        (
            None,
            q::ExplorerStats {
                count: 2,
                unscored: 2,
                ..Default::default()
            },
        ),
        (
            Some(e4),
            q::ExplorerStats {
                count: 1,
                white_wins: 1,
                rating_sum: [2100, 0],
                rating_count: [1, 0],
                ..Default::default()
            },
        ),
    ]);
    db.read(&Cancel::default(), |s| {
        check_opening(
            s,
            &GoldenOpening {
                query: &query,
                target: &target,
                rows: &rows,
                continuations: &continuations,
            },
        )
        .unwrap();
        continuations.get_mut(&Some(e4)).unwrap().rating_sum[0] = 2200;
        assert!(matches!(
            check_opening(
                s,
                &GoldenOpening {
                    query: &query,
                    target: &target,
                    rows: &rows,
                    continuations: &continuations
                }
            ),
            Err(chessdb_conformance::Failure::Contract(
                "opening statistics mismatch"
            ))
        ));
        Ok(())
    })
    .unwrap();
}

// An independently defined predicate operates on a native record ID without
// inserting a new variant into ChessDB or modifying the shared replay engine.
struct MinimumId;
impl chessdb::extension::QueryPredicate for MinimumId {
    type Parameters = u64;
    const DESCRIPTOR: chessdb::extension::Descriptor = {
        use chessdb::extension::{Descriptor, Effect, SchemaId, Version};
        Descriptor::new(
            "example.independent",
            "minimum-id",
            Version {
                major: 1,
                minor: 0,
                patch: 0,
            },
            SchemaId::new("example.independent", "minimum-id", 1),
            SchemaId::new("example.independent", "boolean", 1),
            Effect::ReadOnly,
        )
    };
    fn encode(p: &u64) -> Result<Vec<u8>, Error> {
        Ok(p.to_le_bytes().to_vec())
    }
}
struct IdCapabilities;
impl q::Capabilities for IdCapabilities {
    fn field(&self, _: q::Field) -> bool {
        false
    }
    fn eligibility(&self, e: Eligibility) -> bool {
        e == Eligibility::Games
    }
    fn sort(&self, s: q::Sort) -> bool {
        s == q::Sort::Id
    }
    fn projection(&self, p: q::Projection) -> bool {
        p == q::Projection::Ids
    }
    fn record_atom(&self, a: &q::RecordAtom) -> bool {
        matches!(a, q::RecordAtom::Extension(_))
    }
    fn extension_predicate(&self, p: &chessdb::extension::Predicate) -> bool {
        use chessdb::extension::QueryPredicate;
        p.descriptor() == MinimumId::DESCRIPTOR && p.parameters().len() == 8
    }
}
enum IdPlan {
    Constant(bool),
    Minimum(u64),
    All(Vec<IdPlan>),
    Any(Vec<IdPlan>),
    Not(Box<IdPlan>),
}
impl IdPlan {
    fn compile(e: &q::Expr<q::RecordAtom>) -> Result<Self, Error> {
        Ok(match e {
            q::Expr::True => Self::Constant(true),
            q::Expr::False => Self::Constant(false),
            q::Expr::Atom(q::RecordAtom::Extension(p)) => Self::Minimum(u64::from_le_bytes(
                p.parameters()
                    .try_into()
                    .map_err(|_| Error::Invalid("minimum-id width".into()))?,
            )),
            q::Expr::All(v) => Self::All(v.iter().map(Self::compile).collect::<Result<_, _>>()?),
            q::Expr::Any(v) => Self::Any(v.iter().map(Self::compile).collect::<Result<_, _>>()?),
            q::Expr::Not(e) => Self::Not(Box::new(Self::compile(e)?)),
            _ => return Err(Error::Unsupported("independent predicate")),
        })
    }
    fn matches(&self, id: GameId) -> bool {
        match self {
            Self::Constant(v) => *v,
            Self::Minimum(v) => id.0 >= *v,
            Self::All(v) => v.iter().all(|p| p.matches(id)),
            Self::Any(v) => v.iter().any(|p| p.matches(id)),
            Self::Not(p) => !p.matches(id),
        }
    }
}
impl FixtureSession<'_> {
    fn extension_page(&self, query: &q::Query, request: &q::PageRequest) -> Result<q::Page, Error> {
        self.1.check()?;
        q::validate_capabilities(query, &IdCapabilities)?;
        let plan = IdPlan::compile(query.expression())?;
        let mut collector =
            chessdb_exec::query::PageCollector::new(self.snapshot(), query, request)?;
        for (&id, record) in &self.0.records {
            self.1.check()?;
            if !self.0.deleted.contains(&id)
                && query.eligibility().accepts(record.attributes.kind)
                && plan.matches(id)
            {
                collector.push(id, &IdOnly)?;
                if collector.ordered_id_complete() {
                    break;
                }
            }
        }
        Ok(collector.finish()?)
    }
}
#[test]
fn independent_driver_compiles_and_executes_custom_predicate() {
    use chessdb::extension::Predicate;
    let db = fixture();
    let query = |min| {
        q::Query::new(q::Expr::atom(q::RecordAtom::Extension(
            Predicate::new::<MinimumId>(&min).unwrap(),
        )))
    };
    db.read(&Cancel::default(), |s| {
        let selected = query(19);
        let page = s.extension_page(&selected, &q::PageRequest::new(1).unwrap())?;
        assert_eq!(page.ids, [GameId(19)]);
        let cursor = page.next.unwrap();
        let next = q::PageRequest::new(1).unwrap().after(cursor);
        assert_eq!(s.extension_page(&selected, &next)?.ids, [GameId(u64::MAX)]);
        assert!(matches!(
            s.extension_page(&query(20), &next),
            Err(Error::CursorQueryMismatch)
        ));
        assert_eq!(
            s.extension_page(&selected, &q::PageRequest::count_only())?
                .exact_total,
            Some(2)
        );
        let negated = q::Query::new(selected.expression().clone().negate());
        assert_eq!(
            s.extension_page(&negated, &q::PageRequest::new(3).unwrap())?
                .ids,
            [GameId(0)]
        );
        let unsupported = q::Query::new(q::Expr::True.or(q::Expr::atom(q::RecordAtom::Metadata(
            q::MetadataAtom::Present(q::Field::Score),
        ))));
        assert!(matches!(
            s.extension_page(&unsupported, &q::PageRequest::new(3).unwrap()),
            Err(Error::Unsupported(_))
        ));
        Ok(())
    })
    .unwrap();
}

#[test]
fn native_ordered_page_without_shared_collector() {
    let db = fixture();
    let query = q::Query::new(q::Expr::True);
    let snapshot = db.snapshot;
    let keys: Vec<_> = db
        .records
        .keys()
        .map(|id| q::Sort::Id.key(*id, &IdOnly).unwrap())
        .collect();
    let request = q::PageRequest::new(2).unwrap();
    assert_eq!(request.limit(), 2);
    assert!(!request.is_count_only());
    assert_eq!(
        request.validated_boundary(snapshot, &query, None).unwrap(),
        None
    );
    let first = request
        .finish_ordered(snapshot, &query, None, &keys[..2], true, None)
        .unwrap();
    assert_eq!(first.ids, [GameId(0), GameId(19)]);
    let resume = q::PageRequest::new(2).unwrap().after(first.next.unwrap());
    assert_eq!(
        resume
            .validated_boundary(snapshot, &query, None)
            .unwrap()
            .unwrap()
            .id(),
        GameId(19)
    );
    let final_page = resume
        .finish_ordered(snapshot, &query, None, &keys[2..], false, None)
        .unwrap();
    assert_eq!(final_page.ids, [GameId(u64::MAX)]);
    assert!(final_page.next.is_none());
    assert!(
        resume
            .finish_ordered(snapshot, &query, None, &keys[..1], false, None)
            .is_err()
    );
    assert!(matches!(
        resume.validated_boundary(
            q::Snapshot {
                generation: snapshot.generation + 1,
                ..snapshot
            },
            &query,
            None
        ),
        Err(q::QueryError::StaleCursor)
    ));
    assert!(matches!(
        resume.validated_boundary(snapshot, &q::Query::new(q::Expr::False), None),
        Err(q::QueryError::CursorQueryMismatch)
    ));
    assert!(
        request
            .finish_ordered(snapshot, &query, None, &[keys[1], keys[0]], false, None)
            .is_err()
    );
    assert!(
        request
            .finish_ordered(snapshot, &query, None, &keys[..1], true, None)
            .is_err()
    );
    let count = q::PageRequest::count_only();
    assert!(count.is_count_only());
    assert_eq!(
        count
            .finish_ordered(snapshot, &query, None, &[], false, Some(3))
            .unwrap()
            .exact_total,
        Some(3)
    );
}

impl chessdb::lifecycle::RecordIdentityInspection for FixtureSession<'_> {
    fn record_identity(&self, id: GameId) -> Result<chessdb::lifecycle::RecordIdentity, Error> {
        use chessdb::lifecycle::{RecordIdentity, RecordState};
        self.1.check()?;
        let record = self.0.records.get(&id).ok_or(Error::NotFound)?;
        Ok(RecordIdentity {
            id,
            kind: Some(record.attributes.kind),
            state: if self.0.deleted.contains(&id) {
                RecordState::MarkedDeleted
            } else {
                RecordState::Active
            },
        })
    }
}
impl chessdb::lifecycle::LifecycleRead for FixtureSession<'_> {
    fn supports_selection(
        &self,
        kind: Eligibility,
        state: chessdb::lifecycle::StateSelection,
    ) -> bool {
        use chessdb::lifecycle::StateSelection as S;
        self.supports_eligibility(kind) && matches!(state, S::Active | S::MarkedDeleted | S::Any)
    }
    fn browse_selected(
        &self,
        kind: Eligibility,
        state: chessdb::lifecycle::StateSelection,
        request: &q::PageRequest,
    ) -> Result<q::Page, Error> {
        use chessdb::lifecycle::RecordIdentityInspection;
        self.1.check()?;
        if !self.supports_selection(kind, state) {
            return Err(Error::Unsupported("lifecycle selection"));
        }
        let query = chessdb::lifecycle::selection_query(kind, state);
        let mut collector =
            chessdb_exec::query::PageCollector::new(self.snapshot(), &query, request)?;
        for &id in self.0.records.keys() {
            let identity = self.record_identity(id)?;
            if identity.kind.is_some_and(|k| kind.accepts(k)) && state.accepts(identity.state) {
                collector.push(id, &IdOnly)?;
                if collector.ordered_id_complete() {
                    break;
                }
            }
        }
        Ok(collector.finish()?)
    }
    fn read_selected(
        &self,
        id: GameId,
        _: &mut (),
    ) -> Result<ReadRecord<StoredLogicalCoverage>, Error> {
        use chessdb::lifecycle::RecordIdentityInspection;
        let identity = self.record_identity(id)?;
        Ok(ReadRecord {
            record: self.0.records[&id].clone(),
            coverage: StoredLogicalCoverage,
            state: identity.state,
        })
    }
}
#[test]
fn deleted_playable_record_retains_body_and_cursor_scope() {
    use chessdb::lifecycle::{
        LifecycleRead, RecordIdentityInspection, RecordState, StateSelection as S,
    };
    let mut db = fixture();
    db.deleted.insert(GameId(19));
    db.read(&Cancel::default(), |s| {
        let id = GameId(19);
        let identity = s.record_identity(id)?;
        assert!(identity.is_playable());
        assert_eq!(identity.kind, Some(q::RecordKind::Game));
        assert_eq!(identity.state, RecordState::MarkedDeleted);
        assert!(matches!(s.read_record(id, &mut ()), Err(Error::NotFound)));
        let selected = s.read_selected(id, &mut ())?;
        selected
            .record
            .attributes
            .validate_playable(&selected.record.game)?;
        assert_eq!(selected.record, db.records[&id]);
        assert_eq!(selected.state, RecordState::MarkedDeleted);
        assert_eq!(
            s.browse(Eligibility::Games, &q::PageRequest::new(3)?)?.ids,
            [GameId(0), GameId(u64::MAX)]
        );
        assert_eq!(
            s.browse_selected(
                Eligibility::Games,
                S::MarkedDeleted,
                &q::PageRequest::new(3)?
            )?
            .ids,
            [id]
        );
        let page = s.browse_selected(Eligibility::Games, S::Any, &q::PageRequest::new(1)?)?;
        let cursor = page.next.unwrap();
        let wire = cursor.encode()?;
        let query = chessdb::lifecycle::selection_query(Eligibility::Games, S::Any);
        assert_eq!(
            q::Cursor::decode(&wire, s.snapshot(), &query, None)?,
            cursor
        );
        let active = chessdb::lifecycle::selection_query(Eligibility::Games, S::Active);
        assert!(matches!(
            q::Cursor::decode(&wire, s.snapshot(), &active, None),
            Err(q::QueryError::CursorQueryMismatch)
        ));
        assert!(matches!(
            s.browse(Eligibility::Games, &q::PageRequest::new(1)?.after(cursor)),
            Err(Error::CursorQueryMismatch)
        ));
        assert!(matches!(
            q::validate_capabilities(&query, &IdCapabilities),
            Err(q::QueryError::Unsupported(_))
        ));
        Ok(())
    })
    .unwrap();
}

#[test]
fn ranked_native_pagination_keeps_ties_missing_and_exact_total() {
    let snapshot = fixture().snapshot;
    let query = q::Query::new(q::Expr::True).with_sort(q::Sort::WhiteEloDescending);
    let mut db = fixture();
    db.records
        .get_mut(&GameId(0))
        .unwrap()
        .game
        .header
        .white_elo = Fact::Value(2400);
    db.records
        .get_mut(&GameId(19))
        .unwrap()
        .game
        .header
        .white_elo = Fact::Value(2400);
    // Equal ratings use the source-local ID as the deterministic tie breaker;
    // an unknown rating sorts last even for descending rank.
    let mut keys: Vec<_> = db
        .records
        .iter()
        .rev()
        .map(|(id, r)| query.sort().key(*id, &GameFacts(&r.game)).unwrap())
        .collect();
    keys.sort();
    assert_eq!(
        keys.iter().map(|k| k.id()).collect::<Vec<_>>(),
        [GameId(0), GameId(19), GameId(u64::MAX)]
    );
    let request = q::PageRequest::new(1).unwrap().with_total();
    let first = request
        .finish_ordered(snapshot, &query, None, &keys[..1], true, Some(3))
        .unwrap();
    assert_eq!(first.ids, [GameId(0)]);
    let token = first.next.unwrap().encode().unwrap();
    let cursor = q::Cursor::decode(&token, snapshot, &query, None).unwrap();
    let second = q::PageRequest::new(1)
        .unwrap()
        .after(cursor)
        .with_total()
        .finish_ordered(snapshot, &query, None, &keys[1..2], true, Some(3))
        .unwrap();
    assert_eq!(second.ids, [GameId(19)]);
    assert_eq!(second.exact_total, Some(3));
    let end = q::PageRequest::new(1)
        .unwrap()
        .after(second.next.unwrap())
        .with_total()
        .finish_ordered(snapshot, &query, None, &keys[2..], false, Some(3))
        .unwrap();
    assert_eq!(end.ids, [GameId(u64::MAX)]);
    assert_eq!(end.exact_total, Some(3));
    assert!(end.next.is_none());
    assert!(matches!(
        q::Cursor::decode(
            &token,
            snapshot,
            &query.clone().with_sort(q::Sort::Id),
            None
        ),
        Err(q::QueryError::CursorQueryMismatch)
    ));
}

#[test]
fn independently_replayed_long_game_explorer_finds_position_after_ply_512() {
    use chessdb::read::OpeningRows;
    use chessdb::record::{Annotation, Node};
    let mut db = fixture();
    let r = db.records.get_mut(&GameId(19)).unwrap();
    let mut board = gigachess::Board::startpos();
    let mut append = |from: u8, to: u8| {
        let mv = *board
            .legal_moves()
            .iter()
            .find(|m| (m.from().index() as u8) == from && (m.to().index() as u8) == to)
            .unwrap();
        board.play_checkered(mv).unwrap();
        r.game.line.moves.push(Node {
            word: mv.word(),
            annotation: Annotation {
                before: vec![],
                after: vec![],
                nags: vec![],
            },
            alternatives: vec![],
        });
    };
    for _ in 0..128 {
        append(6, 21);
        append(62, 45);
        append(21, 6);
        append(45, 62);
    }
    append(12, 28);
    r.game.header.mainline_plies = 513;
    r.attributes = RecordAttributes::authored(&r.game).unwrap();
    let target = q::ExactPosition::from_board(&board);
    db.read(&Cancel::default(), |s| {
        let page = s.opening_rows(
            &q::Query::new(q::Expr::True),
            &target,
            &q::PageRequest::new(1)?.with_total(),
        )?;
        assert_eq!(
            page.rows,
            [q::ExplorerRow {
                id: GameId(19),
                ply: 513,
                next: None
            }]
        );
        assert_eq!(page.page.exact_total, Some(1));
        assert!(page.page.next.is_none());
        Ok(())
    })
    .unwrap();
}

#[test]
fn prepared_opening_conformance_and_fault_isolation() {
    use chessdb::read::{OpeningPreparationLimits, PreparedOpeningExplorer};
    use chessdb_conformance::{GoldenOpening, GoldenPreparedOpening, check_prepared_opening};

    let mut db = fixture();
    let board = gigachess::Board::startpos();
    let e4 = board
        .legal_moves()
        .into_iter()
        .find(|m| (m.from().index() as u8) == 12 && (m.to().index() as u8) == 28)
        .unwrap();
    let mut after_e4 = board;
    after_e4.play_fast(e4).unwrap();
    let e4_word = e4.word();

    let r0 = db.records.get_mut(&GameId(0)).unwrap();
    r0.game.header.white_elo = Fact::Value(2650);
    r0.game.header.black_elo = Fact::Value(2600);
    r0.game.header.result = Fact::Value(q::Score::Draw);

    let r19 = db.records.get_mut(&GameId(19)).unwrap();
    r19.game.header.result = Fact::Value(q::Score::WhiteWin);
    r19.game.header.white_elo = Fact::Value(2750);
    r19.game.header.mainline_plies = 1;
    r19.game.line.moves.push(chessdb::record::Node {
        word: e4_word,
        annotation: chessdb::record::Annotation {
            before: vec![],
            after: vec![],
            nags: vec![],
        },
        alternatives: vec![],
    });
    r19.attributes = RecordAttributes::authored(&r19.game).unwrap();

    let mut stale = fixture();
    stale.snapshot.generation += 1;

    let query = q::Query::new(q::Expr::True);
    let target = q::ExactPosition::from_board(&board);
    let mismatch_target = q::ExactPosition::from_board(&after_e4);
    let rows = [
        q::ExplorerRow {
            id: GameId(0),
            ply: 0,
            next: None,
        },
        q::ExplorerRow {
            id: GameId(19),
            ply: 0,
            next: Some(e4_word),
        },
        q::ExplorerRow {
            id: GameId(u64::MAX),
            ply: 0,
            next: None,
        },
    ];
    let continuations = BTreeMap::from([
        (
            None,
            q::ExplorerStats {
                count: 2,
                draws: 1,
                unscored: 1,
                rating_sum: [2650, 2600],
                rating_count: [1, 1],
                ..Default::default()
            },
        ),
        (
            Some(e4_word),
            q::ExplorerStats {
                count: 1,
                white_wins: 1,
                rating_sum: [2750, 0],
                rating_count: [1, 0],
                ..Default::default()
            },
        ),
    ]);

    let golden = GoldenPreparedOpening {
        opening: GoldenOpening {
            query: &query,
            target: &target,
            rows: &rows,
            continuations: &continuations,
        },
        additional_sorts: &[
            q::Sort::WhiteEloDescending,
            q::Sort::BlackEloDescending,
            q::Sort::StrongestDescending,
        ],
        mismatch_target: &mismatch_target,
        stale_database: Some(&stale),
    };
    check_prepared_opening(&db, &golden).unwrap();

    // A transactional read may reject its outer scope after the callback has
    // already observed cancellation. It must never mask an invalid inner result.
    db.reject_cancelled_read_exit = true;
    check_prepared_opening(&db, &golden).unwrap();
    for fault in ["count", "statistics", "rows", "prepare"] {
        db.bad_cancel_operation = Some(fault);
        assert!(
            matches!(
                check_prepared_opening(&db, &golden),
                Err(chessdb_conformance::Failure::Contract(_))
            ),
            "outer Cancelled masked injected {fault} fault"
        );
    }
    db.bad_cancel_operation = None;
    db.reject_cancelled_read_exit = false;

    // Unrelated metadata fault isolation: an undecodable WhiteElo or Score does not
    // fail membership preparation, count, or Sort::Id pagination, while failing
    // closed when statistics or Elo ranking needs the corrupt fact.
    db.records
        .get_mut(&GameId(u64::MAX))
        .unwrap()
        .game
        .header
        .white_elo = Fact::Undecodable;
    let prepared = db
        .read(&Cancel::default(), |s| {
            s.prepare_opening(
                &q::Query::new(q::Expr::True).with_sort(q::Sort::YearDescending),
                &target,
                OpeningPreparationLimits::default(),
            )
        })
        .unwrap();
    db.read(&Cancel::default(), |s| {
        assert_eq!(s.prepared_opening_count(&prepared)?, 3);
        assert_eq!(
            s.prepared_opening_rows(&prepared, &query, &target, &q::PageRequest::new(3).unwrap(),)?
                .rows
                .len(),
            3
        );
        assert_eq!(
            s.prepared_opening_statistics(&prepared).unwrap_err().kind(),
            ErrorKind::Corrupt
        );
        assert_eq!(
            s.prepared_opening_rows(
                &prepared,
                &q::Query::new(q::Expr::True).with_sort(q::Sort::WhiteEloDescending),
                &target,
                &q::PageRequest::new(3).unwrap(),
            )
            .unwrap_err()
            .kind(),
            ErrorKind::Corrupt
        );
        Ok(())
    })
    .unwrap();
}
