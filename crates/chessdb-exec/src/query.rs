//! Optional compiled query execution. Native engines may use individual algorithms.
use crate::matcher;
use chessdb::query::*;
use chessdb::text::{Needle, fold_into};
use chessdb::{GameId, MoveNumbering, OccurrenceRef};
use gigachess::{Board, Color, Role};
use std::collections::BTreeMap;
/// Optional annotation evaluator for reference replay, not part of metadata views.
pub trait EvaluationView: MetadataView {
    fn annotation(
        &self,
        _predicate: &crate::annotation::Compiled,
        _scratch: &mut String,
    ) -> Result<Truth> {
        Err(QueryError::Unsupported("annotation predicate"))
    }
}
#[inline]
fn add(v: &mut u64, n: u64) -> Result<()> {
    *v = v.checked_add(n).ok_or(QueryError::ResourceLimit)?;
    Ok(())
}
#[derive(Clone, Debug)]
enum BoardOp {
    Exact(ExactPosition),
    Material(Box<crate::material::Material>, usize),
    Fragment(matcher::Pattern),
    RoleCount(Color, Role, u8, u8),
    PawnMask(Color, u64),
}
pub struct CompiledBoard(Expr<BoardOp>, bool, bool, usize);
impl CompiledBoard {
    pub fn new(expr: &Expr<BoardAtom>) -> Result<Self> {
        expr.validate(BoardAtom::validate)?;
        let mut checkers = false;
        let mut material_bounds = false;
        let mut material_slots = 0;
        let compiled = expr.compile(&mut |a| {
            Ok(match a {
                BoardAtom::Exact(p) => {
                    checkers = true;
                    BoardOp::Exact(p.clone())
                }
                BoardAtom::Fragment(f) => BoardOp::Fragment(matcher::Pattern::new(f)?),
                BoardAtom::Material(m) => {
                    material_bounds = true;
                    let slot = material_slots;
                    material_slots += 1;
                    BoardOp::Material(Box::new(crate::material::Material::new(m)?), slot)
                }
                BoardAtom::RoleCount {
                    color,
                    role,
                    min,
                    max,
                } => BoardOp::RoleCount(*color, *role, *min, *max),
                BoardAtom::PawnMask { color, mask } => BoardOp::PawnMask(*color, *mask),
                _ => return Err(QueryError::Unsupported("board atom")),
            })
        })?;
        Ok(Self(compiled, checkers, material_bounds, material_slots))
    }
    pub fn needs_checkers(&self) -> bool {
        self.1
    }
    /// Conservative proof from a storage-provided overapproximation.
    /// For OR every alternative must be impossible; NOT is not inferred.
    pub fn material_impossible(&self, bounds: &crate::material::MaterialBounds) -> bool {
        if !self.2 {
            return false;
        }
        fn prove(e: &Expr<BoardOp>, b: &crate::material::MaterialBounds) -> bool {
            match e {
                Expr::False => true,
                Expr::Atom(BoardOp::Material(m, _)) => !m.may_match_bounds(b),
                Expr::All(v) => v.iter().any(|x| prove(x, b)),
                Expr::Any(v) => v.iter().all(|x| prove(x, b)),
                _ => false,
            }
        }
        prove(&self.0, bounds)
    }
    /// Sufficient, never necessary, proof that this board and every
    /// forward continuation cannot satisfy the expression. Negation never
    /// inherits a positive impossibility proof. The bound is valid only
    /// within the current line/subtree, not an unvisited sibling.
    pub fn future_impossible(&self, board: &Board) -> bool {
        if !self.2 {
            return false;
        }
        fn prove(expr: &Expr<BoardOp>, board: &Board) -> bool {
            match expr {
                Expr::False => true,
                Expr::Atom(BoardOp::Material(m, _)) => m.hopeless(board),
                Expr::All(v) => v.iter().any(|x| prove(x, board)),
                Expr::Any(v) => v.iter().all(|x| prove(x, board)),
                _ => false,
            }
        }
        prove(&self.0, board)
    }
    fn holds_cached(
        &self,
        board: &Board,
        cache: &mut [MaterialCache],
        epochs: MaterialEpochs,
    ) -> bool {
        self.0
            .evaluate(&mut |a| {
                Ok(Truth::known(match a {
                    BoardOp::Material(m, slot) => cache[*slot].holds(m, board, epochs),
                    BoardOp::Exact(p) => p.holds(board),
                    BoardOp::Fragment(p) => p.holds(board),
                    BoardOp::RoleCount(c, r, min, max) => {
                        matcher::material_holds(board, *c, *r, *min, *max)
                    }
                    BoardOp::PawnMask(c, m) => matcher::pawns_hold(board, *c, Some(*m)),
                }))
            })
            .expect("pure board evaluation")
            == Truth::Yes
    }
    fn future_impossible_cached(
        &self,
        board: &Board,
        cache: &mut [MaterialCache],
        epochs: MaterialEpochs,
    ) -> bool {
        if !self.2 {
            return false;
        }
        fn prove(
            e: &Expr<BoardOp>,
            board: &Board,
            cache: &mut [MaterialCache],
            epochs: MaterialEpochs,
        ) -> bool {
            match e {
                Expr::False => true,
                Expr::Atom(BoardOp::Material(m, slot)) => cache[*slot].hopeless(m, board, epochs),
                Expr::All(v) => v.iter().any(|x| prove(x, board, cache, epochs)),
                Expr::Any(v) => v.iter().all(|x| prove(x, board, cache, epochs)),
                _ => false,
            }
        }
        prove(&self.0, board, cache, epochs)
    }
    pub fn holds(&self, board: &Board) -> bool {
        self.0
            .evaluate(&mut |a| {
                Ok(Truth::known(match a {
                    BoardOp::Exact(p) => p.holds(board),
                    BoardOp::Material(m, _) => m.holds(board),
                    BoardOp::Fragment(p) => p.holds(board),
                    BoardOp::RoleCount(c, r, min, max) => {
                        matcher::material_holds(board, *c, *r, *min, *max)
                    }
                    BoardOp::PawnMask(c, m) => matcher::pawns_hold(board, *c, Some(*m)),
                }))
            })
            .expect("pure board evaluation")
            == Truth::Yes
    }
}
/// P3 transition dependencies. Each material leaf has its own cache;
/// no position fragment or mixed expression is cached as a whole.
#[derive(Clone, Copy, Default)]
struct MaterialEpochs {
    counts: u64,
    pawns: u64,
}
impl MaterialEpochs {
    fn advance(&mut self, b: &Board, word: u16) {
        let m = gigachess::Move::from_word(word);
        if m.is_null() {
            return;
        }
        let pawn = b.piece_bb(b.turn(), Role::Pawn) & (1u64 << (m.from().index() as u8)) != 0;
        if m.promotion().is_some()
            || b.occ_color(b.turn().other()) & (1u64 << (m.to().index() as u8)) != 0
            || (pawn && (m.from().index() as u8) % 8 != (m.to().index() as u8) % 8)
        {
            self.counts += 1;
            self.pawns += 1;
        } else if pawn {
            self.pawns += 1;
        }
    }
}
#[derive(Clone, Copy, Default)]
struct MaterialCache {
    epoch: u64,
    holds: Option<bool>,
    hopeless: Option<bool>,
}
impl MaterialCache {
    fn prepare(&mut self, m: &crate::material::Material, epochs: MaterialEpochs) {
        let e = if m.pawn_geometry_sensitive() {
            epochs.pawns
        } else {
            epochs.counts
        };
        if self.epoch != e {
            *self = Self {
                epoch: e,
                ..Default::default()
            };
        }
    }
    fn holds(&mut self, m: &crate::material::Material, b: &Board, e: MaterialEpochs) -> bool {
        self.prepare(m, e);
        *self.holds.get_or_insert_with(|| m.holds(b))
    }
    fn hopeless(&mut self, m: &crate::material::Material, b: &Board, e: MaterialEpochs) -> bool {
        // Hopelessness depends only on counts, but reusing the geometry
        // epoch is conservative and avoids a second cache key.
        self.prepare(m, e);
        *self.hopeless.get_or_insert_with(|| m.hopeless(b))
    }
}

/// Specialized mainline ID-only execution of one positive material
/// existential. All matching, numbering and persistence primitives are
/// shared with ReplayState. This is not a second query contract.
pub struct MaterialExistence<'a> {
    material: &'a crate::material::Material,
    window: Window,
}
impl<'a> MaterialExistence<'a> {
    pub fn state(&self, start: &Board) -> MaterialExistenceState<'a> {
        MaterialExistenceState {
            material: self.material,
            window: self.window,
            labels: MoveLabels::new(start),
            cache: MaterialCache::default(),
            epochs: MaterialEpochs::default(),
            persistence: Persistence::default(),
            found: false,
            done: false,
        }
    }
}
pub struct MaterialExistenceState<'a> {
    material: &'a crate::material::Material,
    window: Window,
    labels: MoveLabels,
    cache: MaterialCache,
    epochs: MaterialEpochs,
    persistence: Persistence,
    found: bool,
    done: bool,
}
impl MaterialExistenceState<'_> {
    pub fn found(&self) -> bool {
        self.found
    }
    pub fn done(&self) -> bool {
        self.done
    }
    /// Native contiguous replay, including the initial and terminal board.
    #[inline]
    pub fn observe(&mut self, b: &Board, ply: u32, next: Option<u16>) {
        if self.done {
            return;
        }
        let label = self.labels.at(ply, self.window.numbering());
        if label > u32::from(self.window.last()) {
            self.done = true;
            return;
        }
        let matched = label >= u32::from(self.window.first())
            && self.cache.holds(self.material, b, self.epochs);
        if self
            .persistence
            .observe(self.window, ply, label, matched)
            .is_some()
        {
            self.found = true;
            self.done = true;
            return;
        }
        if !matched && self.cache.hopeless(self.material, b, self.epochs) {
            self.done = true;
            return;
        }
        if let Some(word) = next {
            self.epochs.advance(b, word);
        }
    }
}

/// Observed execution facts, not storage-independent cost estimates.
/// Counts refer to eligible header records, not physical slots or I/O.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct ExecutionDiagnostics {
    pub header_only: bool,
    pub resumed_id_scan: bool,
    pub eligible_headers: u64,
    pub header_accepted: u64,
    pub header_rejected: u64,
    pub summary_records: u64,
    pub summary_decided: u64,
    pub summary_sampled: u64,
    pub summary_sample_possible: u64,
    pub replayed_records: u64,
    pub matches: u64,
    /// Distinct records whose annotation payloads were inspected.
    /// None means the operation did not measure this counter.
    pub annotation_payload_records: Option<u64>,
    /// Distinct records whose move topology was traversed for annotation
    /// attachment resolution. This is not necessarily a board replay.
    pub annotation_topology_records: Option<u64>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MeasuredPage {
    pub page: Page,
    pub diagnostics: ExecutionDiagnostics,
}

/// Exact membership count. Each qualifying record is observed once.
/// No ranking, metadata, heap, cursor or execution-mode branch.
#[derive(Clone, Copy, Debug, Default)]
pub struct MatchCount(u64);
impl MatchCount {
    #[inline(always)]
    pub fn observe(&mut self) -> Result<()> {
        add(&mut self.0, 1)
    }
    pub fn total(self) -> u64 {
        self.0
    }
}
/// Driver execution SPI: one bounded top-(limit+1) selection with an
/// optional native payload. Validate the cold cursor binding once, then
/// rank only canonical keys. The same implementation powers ID pages and
/// explorer rows; drivers with already ordered storage can use
/// PageRequest::finish_ordered instead.
///
/// Offer each qualifying record exactly once. Native keys must be produced
/// with this query's Sort::key semantics, including missing values and ID
/// tie-breaking. A precomputed key does not establish membership by itself.
pub struct RankedPage<'a, T> {
    prepared: PreparedPage<'a>,
    sort: Sort,
    limit: usize,
    after: Option<SortKey>,
    exact_total: bool,
    rows: BTreeMap<SortKey, T>,
    worst: Option<SortKey>,
    total: u64,
}
impl<'a, T> RankedPage<'a, T> {
    pub fn new(
        snapshot: Snapshot,
        query: &'a Query,
        request: &'a PageRequest,
        opening: Option<&'a ExactPosition>,
    ) -> Result<Self> {
        let prepared = request.prepare(snapshot, query, opening)?;
        let after = prepared.boundary();
        Ok(Self {
            prepared,
            sort: query.sort(),
            limit: request.limit(),
            after,
            exact_total: request.wants_total(),
            rows: BTreeMap::new(),
            worst: None,
            total: 0,
        })
    }
    #[inline]
    pub fn push(&mut self, id: GameId, view: &impl MetadataView, payload: T) -> Result<()> {
        if self.limit == 0 {
            return add(&mut self.total, 1);
        }
        self.push_ranked(self.sort.key(id, view)?, payload)
    }
    /// Driver already has a canonical key (e.g. from its native index).
    /// No header materialization or generic metadata lookup is required.
    #[inline]
    pub fn push_ranked(&mut self, key: SortKey, payload: T) -> Result<()> {
        add(&mut self.total, 1)?;
        if self.limit == 0
            || self.after.is_some_and(|after| key <= after)
            || self.worst.is_some_and(|worst| key > worst)
        {
            return Ok(());
        }
        self.rows.insert(key, payload);
        if self.rows.len() > self.limit + 1 {
            self.rows.pop_last();
        }
        if self.rows.len() == self.limit + 1 {
            self.worst = self.rows.last_key_value().map(|(k, _)| *k);
        }
        Ok(())
    }
    pub fn ordered_resume_after(&self) -> Option<GameId> {
        if self.sort == Sort::Id && !self.exact_total {
            self.after.map(|k| k.id())
        } else {
            None
        }
    }
    pub fn ordered_id_complete(&self) -> bool {
        self.sort == Sort::Id && !self.exact_total && self.rows.len() > self.limit
    }
    pub fn finish(mut self) -> Result<(Page, Vec<T>)> {
        let more = self.rows.len() > self.limit;
        if more {
            self.rows.pop_last();
        }
        let mut payloads = Vec::with_capacity(self.rows.len());
        let page = self.prepared.finish_ordered(
            self.rows.into_iter().map(|(k, v)| {
                payloads.push(v);
                k
            }),
            more,
            self.exact_total.then_some(self.total),
        )?;
        Ok((page, payloads))
    }
}

/// ID-only facade over the shared ranked selection. Count-only requests
/// have their own accumulator and never enter the ranking machinery.
pub struct PageCollector<'a>(PageExecution<'a>);
enum PageExecution<'a> {
    Count(MatchCount),
    Ranked(RankedPage<'a, ()>),
}
impl<'a> PageCollector<'a> {
    pub fn new(snapshot: Snapshot, query: &'a Query, request: &'a PageRequest) -> Result<Self> {
        if request.is_count_only() {
            request.validated_boundary(snapshot, query, None)?;
            Ok(Self(PageExecution::Count(MatchCount::default())))
        } else {
            Ok(Self(PageExecution::Ranked(RankedPage::new(
                snapshot, query, request, None,
            )?)))
        }
    }
    #[inline(always)]
    pub fn push(&mut self, id: GameId, view: &impl MetadataView) -> Result<()> {
        match &mut self.0 {
            PageExecution::Count(total) => total.observe(),
            PageExecution::Ranked(page) => page.push_ranked(page.sort.key(id, view)?, ()),
        }
    }
    pub fn ordered_resume_after(&self) -> Option<GameId> {
        match &self.0 {
            PageExecution::Count(_) => None,
            PageExecution::Ranked(page) => page.ordered_resume_after(),
        }
    }
    pub fn ordered_id_complete(&self) -> bool {
        match &self.0 {
            PageExecution::Count(_) => false,
            PageExecution::Ranked(page) => page.ordered_id_complete(),
        }
    }
    pub fn finish(self) -> Result<Page> {
        match self.0 {
            PageExecution::Count(total) => Ok(Page {
                ids: Vec::new(),
                next: None,
                exact_total: Some(total.total()),
            }),
            PageExecution::Ranked(page) => page.finish().map(|v| v.0),
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExplorerPage {
    pub rows: Vec<ExplorerRow>,
    pub snapshot: Snapshot,
    pub continuations: BTreeMap<Option<u16>, ExplorerStats>,
    pub total: u64,
    pub page: Page,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ExplorerOutput {
    Combined,
    Statistics,
    Rows,
}
impl ExplorerOutput {
    pub fn aggregates(self) -> bool {
        self != Self::Rows
    }
    pub fn ranks(self) -> bool {
        self != Self::Statistics
    }
}
impl ExplorerPage {
    pub fn into_statistics(self, query: &Query, target: &ExactPosition) -> OpeningStatistics {
        OpeningStatistics {
            snapshot: self.snapshot,
            selection: query.clone().with_sort(Sort::Id),
            target: target.clone(),
            continuations: self.continuations,
            total: self.total,
        }
    }
    pub fn into_rows(self) -> OpeningRows {
        OpeningRows {
            snapshot: self.snapshot,
            rows: self.rows,
            page: self.page,
        }
    }
}

#[derive(Clone, Debug)]
enum MetadataOp {
    Text(TextField, Needle),
    Number(NumberField, Option<u32>, Option<u32>),
    Date(chessdb::metadata::CompiledDateRange),
    EventDate(chessdb::metadata::CompiledDateRange),
    Rating(PlayerSide, RatingKind, Option<u32>, Option<u32>),
    ReportedCount(CountUnit, Option<u32>, Option<u32>),
    RatingPair(RatingRelation, Range),
    EcoRange(EcoRange),
    Score(Score),
    AwardMethod(AwardMethod),
    TimeControl(TimeControl),
    Presence(Field, bool),
}
pub struct CompiledMetadata(Expr<MetadataOp>);
fn fact<T>(f: Fact<T>, test: impl FnOnce(T) -> bool) -> Result<Truth> {
    match f {
        Fact::Value(v) => Ok(Truth::known(test(v))),
        Fact::Missing => Ok(Truth::Unknown),
        Fact::Undecodable => Err(QueryError::Undecodable("metadata field")),
        Fact::Unsupported => Err(QueryError::Unsupported("metadata field")),
    }
}
fn presence<T>(f: Fact<T>, want_present: bool) -> Result<Truth> {
    match f {
        Fact::Value(_) => Ok(Truth::known(want_present)),
        Fact::Missing => Ok(Truth::known(!want_present)),
        Fact::Undecodable => Err(QueryError::Undecodable("metadata presence")),
        Fact::Unsupported => Err(QueryError::Unsupported("metadata presence")),
    }
}
impl CompiledMetadata {
    /// This execution slice is deliberately metadata-only. Full expressions
    /// have one syntax; unimplemented temporal/terminal projection is refused
    /// rather than silently evaluated as an empty set.
    pub fn new(query: &Query, caps: &impl Capabilities) -> Result<Self> {
        validate_capabilities(query, caps)?;
        if query.projection() != Projection::Ids {
            return Err(QueryError::Unsupported("metadata projection"));
        }
        Ok(Self(query.expression().compile(&mut |a| {
            let RecordAtom::Metadata(m) = a else {
                return Err(QueryError::Unsupported("non-metadata execution"));
            };
            MetadataOp::compile(m, caps)
        })?))
    }
    pub fn evaluate(&self, view: &impl MetadataView, scratch: &mut String) -> Result<Truth> {
        self.0.evaluate(&mut |a| a.evaluate(view, scratch))
    }
}

impl MetadataOp {
    fn compile(m: &MetadataAtom, caps: &impl Capabilities) -> Result<Self> {
        if !m.fields().all(|f| caps.field(f)) {
            return Err(QueryError::Unsupported("metadata field"));
        }
        Ok(match m {
            MetadataAtom::Text { field, mode, value } => {
                Self::Text(*field, Needle::new(value, *mode).expect("validated needle"))
            }
            MetadataAtom::Number { field, min, max } => Self::Number(*field, *min, *max),
            MetadataAtom::Date(r) => Self::Date(chessdb::metadata::CompiledDateRange::new(*r)?),
            MetadataAtom::EventDate(r) => {
                Self::EventDate(chessdb::metadata::CompiledDateRange::new(*r)?)
            }
            MetadataAtom::Rating {
                side,
                kind,
                min,
                max,
            } => Self::Rating(*side, *kind, *min, *max),
            MetadataAtom::ReportedCount { unit, min, max } => {
                Self::ReportedCount(*unit, *min, *max)
            }
            MetadataAtom::RatingPair { relation, range } => Self::RatingPair(*relation, *range),
            MetadataAtom::EcoRange(r) => Self::EcoRange(*r),
            MetadataAtom::Score(s) => Self::Score(*s),
            MetadataAtom::AwardMethod(m) => Self::AwardMethod(*m),
            MetadataAtom::TimeControl(t) => Self::TimeControl(*t),
            MetadataAtom::Missing(f) => Self::Presence(*f, false),
            MetadataAtom::Present(f) => Self::Presence(*f, true),
            _ => return Err(QueryError::Unsupported("metadata atom")),
        })
    }
    fn evaluate(&self, view: &impl MetadataView, scratch: &mut String) -> Result<Truth> {
        match self {
            Self::Text(f, n) => fact(view.text(*f), |v| {
                scratch.clear();
                fold_into(v, scratch);
                n.matches_folded(scratch)
            }),
            Self::Number(f, min, max) => fact(view.number(*f), |v| {
                min.is_none_or(|n| v >= n) && max.is_none_or(|n| v <= n)
            }),
            Self::Date(r) => r.evaluate(view.date()),
            Self::EventDate(r) => r.evaluate(view.event_date()),
            Self::Rating(side, kind, min, max) => fact(view.rating(*side, *kind), |v| {
                min.is_none_or(|n| v >= n) && max.is_none_or(|n| v <= n)
            }),
            Self::ReportedCount(unit, min, max) => match view.reported_count(*unit) {
                Fact::Value(c) if c.unit == *unit => c.matches(*min, *max),
                Fact::Value(_) | Fact::Undecodable => {
                    Err(QueryError::Undecodable("reported count"))
                }
                Fact::Missing => Ok(Truth::Unknown),
                Fact::Unsupported => Err(QueryError::Unsupported("reported count")),
            },
            Self::RatingPair(relation, range) => rating_pair(view, *relation, *range),
            Self::EcoRange(r) => match view.eco_code() {
                Fact::Value(code) => eco_matches(code, *r),
                Fact::Missing => Ok(Truth::Unknown),
                Fact::Undecodable => Err(QueryError::Undecodable("ECO")),
                Fact::Unsupported => Err(QueryError::Unsupported("ECO")),
            },
            Self::Score(s) => fact(view.score(), |v| v == *s),
            Self::AwardMethod(m) => fact(view.award_method(), |v| v == *m),
            Self::TimeControl(t) => fact(view.time_controls(), |v| v.contains(*t)),
            Self::Presence(Field::EcoCode, p) => match view.eco_code() {
                Fact::Value(c) if !eco_valid(c) => Err(QueryError::Undecodable("ECO")),
                f => presence(f, *p),
            },
            Self::Presence(Field::Date, p) => presence(view.date(), *p),
            Self::Presence(Field::EventDate, p) => presence(view.event_date(), *p),
            Self::Presence(Field::Rating(side, kind), p) => presence(view.rating(*side, *kind), *p),
            Self::Presence(Field::ReportedCount(unit), p) => {
                presence(view.reported_count(*unit), *p)
            }
            Self::Presence(Field::Score, p) => presence(view.score(), *p),
            Self::Presence(Field::AwardMethod, p) => presence(view.award_method(), *p),
            Self::Presence(Field::TimeControl, p) => presence(view.time_controls(), *p),
            Self::Presence(Field::Text(f), p) => presence(view.text(*f), *p),
            Self::Presence(Field::Number(f), p) => presence(view.number(*f), *p),
            Self::Presence(_, _) => Err(QueryError::Unsupported("metadata field")),
        }
    }
}

#[derive(Clone, Debug)]
enum ReplayOp {
    Annotation(crate::annotation::Compiled),
    Metadata(MetadataOp),
    Exists(usize),
    Terminal(chessdb::metadata::Ending),
}
struct Clause {
    board: CompiledBoard,
    window: Window,
    positive: bool,
}

/// One compiled record expression and all its existential board clauses.
/// Native backends drive one board traversal. The same-board conjunction
/// is compiled as one board expression, not several existential lanes.
/// Terminal classification uses the final mainline board only. Future
/// sequence and cross-database criteria remain outside this slice.
pub struct ReplayPlan {
    expression: Expr<ReplayOp>,
    clauses: Vec<Clause>,
    projection: Projection,
    terminal: bool,
}
impl ReplayPlan {
    pub fn new(query: &Query, caps: &impl Capabilities) -> Result<Self> {
        validate_capabilities(query, caps)?;
        fn compile(
            e: &Expr<RecordAtom>,
            caps: &impl Capabilities,
            positive: bool,
            clauses: &mut Vec<Clause>,
            terminal: &mut bool,
        ) -> Result<Expr<ReplayOp>> {
            Ok(match e {
                Expr::True => Expr::True,
                Expr::False => Expr::False,
                Expr::Atom(RecordAtom::Annotation(a)) => {
                    // The whole query was validated above. An explicit inventory
                    // uses the predicate-and-inventory capability, not the
                    // default-inventory annotation capability.
                    Expr::Atom(ReplayOp::Annotation(crate::annotation::Compiled::new(a)?))
                }
                Expr::Atom(RecordAtom::Metadata(m)) => {
                    Expr::Atom(ReplayOp::Metadata(MetadataOp::compile(m, caps)?))
                }
                Expr::Atom(RecordAtom::Extension(_)) => {
                    return Err(QueryError::Unsupported(
                        "native extension compiler required",
                    ));
                }
                Expr::Atom(RecordAtom::Terminal(e)) => {
                    *terminal = true;
                    Expr::Atom(ReplayOp::Terminal(*e))
                }
                Expr::Atom(RecordAtom::Exists(p)) => {
                    if clauses.len() >= 64 {
                        return Err(QueryError::ResourceLimit);
                    }
                    let i = clauses.len();
                    clauses.push(Clause {
                        board: CompiledBoard::new(&p.expression)?,
                        window: p.window,
                        positive,
                    });
                    Expr::Atom(ReplayOp::Exists(i))
                }
                Expr::Not(x) => {
                    Expr::Not(Box::new(compile(x, caps, !positive, clauses, terminal)?))
                }
                Expr::All(v) => Expr::All(
                    v.iter()
                        .map(|x| compile(x, caps, positive, clauses, terminal))
                        .collect::<Result<_>>()?,
                ),
                Expr::Any(v) => Expr::Any(
                    v.iter()
                        .map(|x| compile(x, caps, positive, clauses, terminal))
                        .collect::<Result<_>>()?,
                ),
                _ => return Err(QueryError::Unsupported("record expression")),
            })
        }
        let mut clauses = Vec::new();
        let mut terminal = false;
        let expression = compile(query.expression(), caps, true, &mut clauses, &mut terminal)?;
        Ok(Self {
            expression,
            clauses,
            projection: query.projection(),
            terminal,
        })
    }
    pub fn material_existence(&self) -> Option<MaterialExistence<'_>> {
        if self.projection != Projection::Ids
            || !matches!(self.expression, Expr::Atom(ReplayOp::Exists(0)))
        {
            return None;
        }
        let c = self.clauses.first()?;
        if c.window.scope() != VariationScope::Mainline {
            return None;
        }
        let Expr::Atom(BoardOp::Material(m, _)) = &c.board.0 else {
            return None;
        };
        Some(MaterialExistence {
            material: m,
            window: c.window,
        })
    }
    pub fn needs_replay(&self) -> bool {
        self.terminal || !self.clauses.is_empty()
    }
    pub fn needs_checkers(&self) -> bool {
        self.terminal || self.clauses.iter().any(|c| c.board.needs_checkers())
    }
    pub fn needs_variation_checkers(&self) -> bool {
        self.clauses
            .iter()
            .any(|c| c.window.scope() == VariationScope::AllVariations && c.board.needs_checkers())
    }
    pub fn needs_variations(&self) -> bool {
        self.clauses
            .iter()
            .any(|c| c.window.scope() == VariationScope::AllVariations)
    }
    /// A conservative header-only decision: unobserved replay predicates
    /// are Unknown. Any needed decoding error defers to complete execution,
    /// preserving Boolean short-circuit error semantics.
    pub fn header_decision(&self, view: &impl MetadataView, scratch: &mut String) -> Option<bool> {
        match self.expression.evaluate(&mut |op| match op {
            ReplayOp::Metadata(m) => m.evaluate(view, scratch),
            ReplayOp::Annotation(_) | ReplayOp::Exists(_) | ReplayOp::Terminal(_) => {
                Ok(Truth::Unknown)
            }
        }) {
            Ok(Truth::Yes) => Some(true),
            Ok(Truth::No) => Some(false),
            _ => None,
        }
    }
    /// Native backends may share one borrowed annotation traversal across
    /// these compiled leaves. The expression and its truth rules remain
    /// owned by this plan; references are valid only for the plan lifetime.
    pub fn annotation_predicates(&self) -> Vec<&crate::annotation::Compiled> {
        fn visit<'a>(e: &'a Expr<ReplayOp>, out: &mut Vec<&'a crate::annotation::Compiled>) {
            match e {
                Expr::Atom(ReplayOp::Annotation(a)) => out.push(a),
                Expr::All(v) | Expr::Any(v) => {
                    for e in v {
                        visit(e, out);
                    }
                }
                Expr::Not(e) => visit(e, out),
                _ => {}
            }
        }
        let mut out = Vec::new();
        visit(&self.expression, &mut out);
        out
    }
    /// Conservative pre-replay decision using actual stored annotation facts
    /// and optional proven-false board lanes. An unresolved board/terminal
    /// predicate stays Unknown. A decoding error defers to final evaluation
    /// (where the ordinary Boolean short circuit determines whether needed).
    /// Only membership may be accepted early; requested positive board
    /// witnesses still require traversal.
    pub fn annotation_decision(
        &self,
        view: &impl EvaluationView,
        scratch: &mut String,
        excluded: u64,
    ) -> Option<bool> {
        match self.expression.evaluate(&mut |op| match op {
            ReplayOp::Metadata(m) => m.evaluate(view, scratch),
            ReplayOp::Annotation(a) => view.annotation(a, scratch),
            ReplayOp::Exists(i) if excluded & (1u64 << i) != 0 => Ok(Truth::No),
            ReplayOp::Exists(_) | ReplayOp::Terminal(_) => Ok(Truth::Unknown),
        }) {
            Ok(Truth::Yes) => Some(true),
            Ok(Truth::No) => Some(false),
            _ => None,
        }
    }
    pub fn has_material_bounds(&self) -> bool {
        self.clauses.iter().any(|c| c.board.2)
    }
    /// Each bit proves that the corresponding existential cannot match
    /// anywhere in its eligible scope. A covered early prefix may tighten
    /// the full-game bounds only when the whole requested window fits.
    pub fn material_exclusions(
        &self,
        full: &crate::material::MaterialBounds,
        early: Option<(u16, &crate::material::MaterialBounds, u32)>,
    ) -> u64 {
        self.clauses.iter().enumerate().fold(0, |mask, (i, c)| {
            let excluded = c.board.material_impossible(full)
                || early.is_some_and(|(fen, b, labels)| {
                    let start = if c.window.numbering() == MoveNumbering::Relative {
                        1
                    } else {
                        u32::from(fen)
                    };
                    u32::from(c.window.last()) < start
                        || (u32::from(c.window.last()) < start + labels
                            && c.board.material_impossible(b))
                });
            if excluded { mask | (1u64 << i) } else { mask }
        })
    }
    /// Evaluate only definitive record-level results from an exclusion
    /// proof. A proved false existential under record NOT can prove true;
    /// a possible existential remains Unknown. No witnesses are invented.
    pub fn summary_decision(
        &self,
        view: &impl MetadataView,
        scratch: &mut String,
        excluded: u64,
    ) -> Option<bool> {
        match self.expression.evaluate(&mut |op| match op {
            ReplayOp::Metadata(m) => m.evaluate(view, scratch),
            ReplayOp::Exists(i) if excluded & (1u64 << i) != 0 => Ok(Truth::No),
            ReplayOp::Annotation(_) | ReplayOp::Exists(_) | ReplayOp::Terminal(_) => {
                Ok(Truth::Unknown)
            }
        }) {
            Ok(Truth::Yes) => Some(true),
            Ok(Truth::No) => Some(false),
            _ => None,
        }
    }
    pub fn state(&self) -> ReplayState<'_> {
        ReplayState {
            plan: self,
            found: vec![false; self.clauses.len()],
            impossible: vec![false; self.clauses.len()],
            variations: self.needs_variations(),
            material_cache: self
                .clauses
                .iter()
                .map(|c| vec![MaterialCache::default(); c.board.3])
                .collect(),
            material_epochs: MaterialEpochs::default(),
            runs: vec![Persistence::default(); self.clauses.len()],
            witnesses: Vec::new(),
            witness_bytes: 0,
            ending: None,
        }
    }
}
/// The caller saves/restores only branch-local runs. Record-level existence
/// survives branch changes, so separate predicates may match on siblings.
pub struct ReplayState<'a> {
    plan: &'a ReplayPlan,
    found: Vec<bool>,
    impossible: Vec<bool>,
    variations: bool,
    material_cache: Vec<Vec<MaterialCache>>,
    material_epochs: MaterialEpochs,
    runs: Vec<Persistence>,
    witnesses: Vec<Witness>,
    witness_bytes: usize,
    ending: Option<chessdb::metadata::Ending>,
}
impl ReplayState<'_> {
    /// Seed only globally proven false existential lanes after reset.
    /// These bounds apply to all eligible branches, not a sibling checkpoint.
    pub fn exclude_material(&mut self, excluded: u64) {
        for (i, v) in self.impossible.iter_mut().enumerate() {
            *v |= excluded & (1u64 << i) != 0;
        }
    }
    pub fn reset(&mut self) {
        self.found.fill(false);
        self.impossible.fill(false);
        self.clear_material_cache();
        self.runs.fill(Persistence::default());
        self.witnesses.clear();
        self.witness_bytes = 0;
        self.ending = None;
    }
    /// True when no additional board can change any existential truth
    /// or requested evidence. Use only on a validated native stream.
    pub fn needs_variations(&self) -> bool {
        self.variations
    }
    pub fn needs_checkers(&self) -> bool {
        self.plan.needs_checkers()
    }
    pub fn needs_variation_checkers(&self) -> bool {
        self.plan.needs_variation_checkers()
    }
    fn needs_more_witnesses(&self, i: usize) -> bool {
        let c = &self.plan.clauses[i];
        c.positive
            && (self.plan.projection == Projection::AllWitnesses
                || (self.plan.projection == Projection::FirstWitnessPerClause
                    && c.window.scope() == VariationScope::AllVariations))
    }
    pub fn decided(&self) -> bool {
        (!self.plan.terminal || self.ending.is_some())
            && self
                .found
                .iter()
                .enumerate()
                .all(|(i, v)| self.impossible[i] || (*v && !self.needs_more_witnesses(i)))
    }
    /// No later endpoint on this line or a descendant anchored here can
    /// supply new requested evidence. A native backend may skip the suffix
    /// only when it has already visited all earlier branch anchors.
    pub fn line_exhausted(&self, labels: MoveLabels, ply: u32, variation: bool) -> bool {
        if !variation && self.plan.terminal && self.ending.is_none() {
            return false;
        }
        self.plan.clauses.iter().enumerate().all(|(i, c)| {
            (variation && c.window.scope() == VariationScope::Mainline)
                || self.impossible[i]
                || (self.found[i] && !self.needs_more_witnesses(i))
                || labels.at(ply, c.window.numbering()) > u32::from(c.window.last())
        })
    }
    /// A backend may reuse its own branch stack and these buffers.
    pub fn save_prefix(&self, out: &mut Vec<Persistence>) {
        out.clear();
        out.extend_from_slice(&self.runs);
    }
    pub fn restore_prefix(&mut self, prefix: &[Persistence]) -> Result<()> {
        if prefix.len() != self.runs.len() {
            return Err(QueryError::Invalid("branch checkpoint width"));
        }
        self.runs.copy_from_slice(prefix);
        Ok(())
    }
    fn clear_material_cache(&mut self) {
        self.material_epochs = MaterialEpochs::default();
        for cache in &mut self.material_cache {
            cache.fill(MaterialCache::default());
        }
    }
    /// Stateless-board callers retain uncached semantics.
    pub fn observe(
        &mut self,
        board: &Board,
        labels: MoveLabels,
        endpoint: OccurrenceRef<'_>,
    ) -> Result<()> {
        self.clear_material_cache();
        self.observe_impl(board, labels, endpoint, false)
    }
    /// Native validated contiguous replay only: each next word must be
    /// applied to this board before the next call. Cache reuse is initially
    /// mainline-only; any all-variation plan uses the uncached evaluator.
    pub fn observe_native(
        &mut self,
        board: &Board,
        labels: MoveLabels,
        endpoint: OccurrenceRef<'_>,
    ) -> Result<()> {
        let reuse = !self.variations && self.plan.has_material_bounds();
        self.observe_impl(board, labels, endpoint, reuse)?;
        if reuse && let Some(word) = endpoint.next {
            self.material_epochs.advance(board, word);
        }
        Ok(())
    }
    fn observe_impl(
        &mut self,
        board: &Board,
        labels: MoveLabels,
        endpoint: OccurrenceRef<'_>,
        reuse: bool,
    ) -> Result<()> {
        if !endpoint.well_formed() || endpoint.variation.len() > 256 {
            return Err(QueryError::Invalid("occurrence identity"));
        }
        if self.plan.terminal && endpoint.variation.is_empty() && endpoint.next.is_none() {
            use chessdb::metadata::Ending;
            self.ending = Some(match (board.in_check(), board.count_legal_moves() == 0) {
                (true, true) => Ending::Mate,
                (true, false) => Ending::Check,
                (false, true) => Ending::Stalemate,
                (false, false) => Ending::Other,
            });
        }
        for i in 0..self.plan.clauses.len() {
            let clause = &self.plan.clauses[i];
            if !endpoint.variation.is_empty() && clause.window.scope() == VariationScope::Mainline {
                continue;
            }
            if self.impossible[i] || (self.found[i] && !self.needs_more_witnesses(i)) {
                continue;
            }
            let label = labels.at(endpoint.ply, clause.window.numbering());
            let matched = label >= u32::from(clause.window.first())
                && label <= u32::from(clause.window.last())
                && if reuse {
                    clause.board.holds_cached(
                        board,
                        &mut self.material_cache[i],
                        self.material_epochs,
                    )
                } else {
                    clause.board.holds(board)
                };
            // Initial qualification deliberately enables persistent bounds
            // only for mainline-only plans. No branch checkpoint can carry
            // impossibility across a sibling or an earlier anchor.
            if !matched
                && !self.variations
                && if reuse {
                    clause.board.future_impossible_cached(
                        board,
                        &mut self.material_cache[i],
                        self.material_epochs,
                    )
                } else {
                    clause.board.future_impossible(board)
                }
            {
                self.impossible[i] = true;
            }
            if let Some(start) = self.runs[i].observe(clause.window, endpoint.ply, label, matched) {
                self.hit(i, endpoint, start)?;
            }
        }
        Ok(())
    }
    /// The parent board was already counted in its prefix run. A branch
    /// root gets its distinct outgoing edge witness without counting that
    /// board a second time or extending the persistence run.
    pub fn branch_root(&mut self, endpoint: OccurrenceRef<'_>) -> Result<()> {
        if endpoint.variation.is_empty()
            || !endpoint.well_formed()
            || endpoint.variation.len() > 256
        {
            return Err(QueryError::Invalid("branch root identity"));
        }
        for i in 0..self.plan.clauses.len() {
            let clause = &self.plan.clauses[i];
            if clause.window.scope() == VariationScope::Mainline {
                continue;
            }
            let run = self.runs[i];
            if let Some(start) = run.witness_at(clause.window, endpoint.ply) {
                self.hit(i, endpoint, start)?;
            }
        }
        Ok(())
    }
    fn hit(&mut self, i: usize, endpoint: OccurrenceRef<'_>, start: u32) -> Result<()> {
        let positive = self.plan.clauses[i].positive;
        let old = if positive
            && self.plan.projection == Projection::FirstWitnessPerClause
            && self.found[i]
        {
            self.witnesses.iter().position(|w| w.clause == i as u32)
        } else {
            None
        };
        let replace = old.filter(|&index| {
            let w = &self.witnesses[index];
            (endpoint.variation, endpoint.ply, endpoint.next)
                < (w.variation.as_slice(), w.ply, w.next)
        });
        let save = positive
            && match self.plan.projection {
                Projection::Ids => false,
                Projection::FirstWitnessPerClause => !self.found[i] || replace.is_some(),
                Projection::AllWitnesses => true,
                _ => return Err(QueryError::Unsupported("witness projection")),
            };
        if save {
            let bytes = std::mem::size_of::<Witness>() + endpoint.variation.len() * 4;
            self.witness_bytes = self
                .witness_bytes
                .checked_add(bytes)
                .ok_or(QueryError::ResourceLimit)?;
            if self.witness_bytes > MAX_WITNESS_BYTES {
                return Err(QueryError::ResourceLimit);
            }
            if let Some(index) = replace {
                let old = self.witnesses.swap_remove(index);
                self.witness_bytes -= std::mem::size_of::<Witness>() + old.variation.len() * 4;
            }
            self.witnesses.push(Witness {
                clause: i as u32,
                game: endpoint.game,
                variation: endpoint.variation.to_vec(),
                ply: endpoint.ply,
                next: endpoint.next,
                start_ply: start,
            });
        }
        self.found[i] = true;
        Ok(())
    }
    /// Call only after traversing all eligible branches or proving
    /// decided(). Evidence is returned only for selected records. Positive
    /// polarity existential leaves have witnesses; negative conclusions do
    /// not. All matching positive leaves are reported, not a minimal proof.
    pub fn finish(
        &mut self,
        view: &impl EvaluationView,
        scratch: &mut String,
    ) -> Result<(Truth, &[Witness])> {
        let value = self.plan.expression.evaluate(&mut |op| match op {
            ReplayOp::Metadata(m) => m.evaluate(view, scratch),
            ReplayOp::Annotation(a) => view.annotation(a, scratch),
            ReplayOp::Exists(i) => Ok(Truth::known(self.found[*i])),
            ReplayOp::Terminal(e) => {
                self.ending
                    .map(|v| Truth::known(v == *e))
                    .ok_or(QueryError::Backend(
                        "terminal classification was not supplied",
                    ))
            }
        })?;
        if value == Truth::Yes {
            self.witnesses.sort_unstable_by(|a, b| {
                (&a.variation, a.ply, a.next, a.clause).cmp(&(
                    &b.variation,
                    b.ply,
                    b.next,
                    b.clause,
                ))
            });
        }
        Ok((
            value,
            if value == Truth::Yes {
                &self.witnesses
            } else {
                &[]
            },
        ))
    }
}

pub struct ExplorerCollector<'a> {
    metadata: CompiledMetadata,
    output: ExplorerOutput,
    page: RankedPage<'a, ExplorerRow>,
    continuations: BTreeMap<Option<u16>, ExplorerStats>,
}
impl<'a> ExplorerCollector<'a> {
    pub fn new(
        snapshot: Snapshot,
        query: &'a Query,
        target: &'a ExactPosition,
        request: &'a PageRequest,
        caps: &impl Capabilities,
    ) -> Result<Self> {
        Self::new_mode(
            snapshot,
            query,
            target,
            request,
            caps,
            ExplorerOutput::Combined,
        )
    }
    pub fn new_mode(
        snapshot: Snapshot,
        query: &'a Query,
        target: &'a ExactPosition,
        request: &'a PageRequest,
        caps: &impl Capabilities,
        output: ExplorerOutput,
    ) -> Result<Self> {
        let metadata = CompiledMetadata::new(query, caps)?;
        if output.aggregates() {
            for f in [
                Field::Score,
                Field::Rating(PlayerSide::White, RatingKind::ELO),
                Field::Rating(PlayerSide::Black, RatingKind::ELO),
            ] {
                if !caps.field(f) {
                    return Err(QueryError::Unsupported("explorer facts"));
                }
            }
        }
        Ok(Self {
            metadata,
            output,
            page: RankedPage::new(snapshot, query, request, Some(target))?,
            continuations: BTreeMap::new(),
        })
    }
    pub fn matches_header(&self, view: &impl MetadataView, scratch: &mut String) -> Result<bool> {
        Ok(self.metadata.evaluate(view, scratch)? == Truth::Yes)
    }
    /// Native adapter calls this exactly once for a qualifying record's
    /// first mainline occurrence. No partial result is delivered on error.
    #[inline(always)]
    pub fn push(
        &mut self,
        id: GameId,
        ply: u32,
        next: Option<u16>,
        view: &impl MetadataView,
    ) -> Result<()> {
        match self.output {
            ExplorerOutput::Rows => self.push_rank(id, ply, next, view),
            ExplorerOutput::Statistics => {
                self.continuations.entry(next).or_default().observe(view)?;
                add(&mut self.page.total, 1)
            }
            ExplorerOutput::Combined => {
                self.continuations.entry(next).or_default().observe(view)?;
                self.push_rank(id, ply, next, view)
            }
        }
    }
    pub fn ordered_id_complete(&self) -> bool {
        self.output == ExplorerOutput::Rows && self.page.ordered_id_complete()
    }
    pub fn ordered_resume_after(&self) -> Option<GameId> {
        if self.output == ExplorerOutput::Rows {
            self.page.ordered_resume_after()
        } else {
            None
        }
    }
    /// Diagnostic only: same aggregate and rank operations as push(),
    /// measured separately. Per-record clock overhead is not removed.
    pub fn push_profiled(
        &mut self,
        id: GameId,
        ply: u32,
        next: Option<u16>,
        view: &impl MetadataView,
    ) -> Result<[u64; 2]> {
        let t = std::time::Instant::now();
        self.continuations.entry(next).or_default().observe(view)?;
        let aggregate = t.elapsed().as_nanos() as u64;
        let t = std::time::Instant::now();
        self.push_rank(id, ply, next, view)?;
        Ok([aggregate, t.elapsed().as_nanos() as u64])
    }
    #[inline(always)]
    fn push_rank(
        &mut self,
        id: GameId,
        ply: u32,
        next: Option<u16>,
        view: &impl MetadataView,
    ) -> Result<()> {
        if self.page.limit == 0 {
            return add(&mut self.page.total, 1);
        }
        self.page
            .push_ranked(self.page.sort.key(id, view)?, ExplorerRow { id, ply, next })
    }
    pub fn finish(self) -> Result<ExplorerPage> {
        let snapshot = self.page.prepared.snapshot();
        let total = self.page.total;
        let (page, rows) = self.page.finish()?;
        Ok(ExplorerPage {
            rows,
            snapshot,
            total,
            continuations: self.continuations,
            page,
        })
    }
}
#[cfg(test)]
fn date_matches(value: PartialDate, range: DateRange) -> Result<Truth> {
    chessdb::metadata::CompiledDateRange::new(range)?.evaluate(Fact::Value(value))
}
#[cfg(test)]
mod tests {
    use super::*;
    use chessdb::text::TextMatch;
    #[test]
    fn exact_match_count_is_checked() {
        let mut count = MatchCount::default();
        count.observe().unwrap();
        assert_eq!(count.total(), 1);
        let mut limit = MatchCount(u64::MAX);
        assert_eq!(limit.observe(), Err(QueryError::ResourceLimit));
        assert_eq!(limit.total(), u64::MAX);
    }
    #[test]
    fn required_annotation_inventory_is_enforced_before_execution() {
        use chessdb::annotation::{Criterion, Inventory, Predicate, Scope};
        let query = Query::new(Expr::atom(RecordAtom::Annotation(Predicate::new(
            Scope::Any,
            Criterion::Any,
        ))))
        .with_annotation_inventory(Inventory::NativeSource);
        assert!(matches!(
            ReplayPlan::new(&query, &Caps),
            Err(QueryError::Unsupported("required annotation inventory"))
        ));
        assert!(
            Query::new(Expr::True)
                .with_annotation_inventory(Inventory::StoredLogical)
                .validate()
                .is_err()
        );
        assert!(
            query
                .clone()
                .with_annotation_inventory(Inventory::Unspecified)
                .validate()
                .is_err()
        );
    }
    #[test]
    fn explicit_inventory_override_is_authoritative_in_replay_compilation() {
        use chessdb::annotation::{Criterion, Inventory, Predicate, Scope};
        struct NativeInventory;
        impl Capabilities for NativeInventory {
            fn field(&self, _: Field) -> bool {
                true
            }
            fn eligibility(&self, _: Eligibility) -> bool {
                true
            }
            fn sort(&self, _: Sort) -> bool {
                true
            }
            fn record_atom(&self, _: &RecordAtom) -> bool {
                true
            }
            fn projection(&self, _: Projection) -> bool {
                true
            }
            fn board_atom(&self, _: &BoardAtom) -> bool {
                true
            }
            fn supports_annotation_inventory(&self, _: &Predicate, i: Inventory) -> bool {
                i == Inventory::NativeSource
            }
        }
        let query = Query::new(Expr::atom(RecordAtom::Annotation(Predicate::new(
            Scope::Any,
            Criterion::Any,
        ))));
        assert!(ReplayPlan::new(&query, &NativeInventory).is_err());
        assert!(
            ReplayPlan::new(
                &query
                    .clone()
                    .with_annotation_inventory(Inventory::NativeSource),
                &NativeInventory
            )
            .is_ok()
        );
        assert!(
            ReplayPlan::new(
                &query.with_annotation_inventory(Inventory::StoredLogical),
                &NativeInventory
            )
            .is_err()
        );
    }
    #[test]
    fn capabilities_are_fail_closed_under_boolean_short_circuit() {
        struct MetadataOnly;
        impl Capabilities for MetadataOnly {
            fn field(&self, _: Field) -> bool {
                true
            }
            fn eligibility(&self, _: Eligibility) -> bool {
                true
            }
            fn sort(&self, _: Sort) -> bool {
                true
            }
            fn record_atom(&self, a: &RecordAtom) -> bool {
                matches!(a, RecordAtom::Metadata(_))
            }
            fn projection(&self, p: Projection) -> bool {
                p == Projection::Ids
            }
        }
        let w = Window::new(1, 2, 1, MoveNumbering::Relative, VariationScope::Mainline).unwrap();
        let ex = Expr::atom(RecordAtom::Exists(
            PositionSearch::new(Expr::True, w).unwrap(),
        ));
        for expr in [
            Expr::True.or(ex.clone()),
            Expr::False.and(ex.clone()),
            ex.negate(),
        ] {
            assert!(matches!(
                ReplayPlan::new(&Query::new(expr), &MetadataOnly),
                Err(QueryError::Unsupported(_))
            ));
        }
        assert!(ReplayPlan::new(&Query::new(Expr::True), &MetadataOnly).is_ok());
        assert!(
            ReplayPlan::new(
                &Query::new(Expr::True).with_projection(Projection::AllWitnesses),
                &MetadataOnly
            )
            .is_err()
        );
    }
    struct Caps;
    struct MainlineCaps;
    impl Capabilities for MainlineCaps {
        fn field(&self, f: Field) -> bool {
            Caps.field(f)
        }
        fn eligibility(&self, e: Eligibility) -> bool {
            Caps.eligibility(e)
        }
        fn sort(&self, s: Sort) -> bool {
            Caps.sort(s)
        }
        fn variation_scope(&self, scope: VariationScope) -> bool {
            scope == VariationScope::Mainline
        }
        fn record_atom(&self, a: &RecordAtom) -> bool {
            Caps.record_atom(a)
        }
        fn board_atom(&self, b: &BoardAtom) -> bool {
            Caps.board_atom(b)
        }
        fn projection(&self, p: Projection) -> bool {
            Caps.projection(p)
        }
    }
    impl Capabilities for Caps {
        fn eco_scheme(&self, _: EcoScheme) -> bool {
            true
        }
        fn variation_scope(&self, _: VariationScope) -> bool {
            true
        }
        fn record_atom(&self, _: &RecordAtom) -> bool {
            true
        }
        fn board_atom(&self, _: &BoardAtom) -> bool {
            true
        }
        fn projection(&self, _: Projection) -> bool {
            true
        }

        fn field(&self, f: Field) -> bool {
            f != Field::Text(TextField::Round)
        }
        fn eligibility(&self, s: Eligibility) -> bool {
            s != Eligibility::GuidingTexts
        }
        fn sort(&self, _: Sort) -> bool {
            true
        }
    }
    struct View<'a> {
        event: Fact<&'a str>,
        site: Fact<&'a str>,
        year: Fact<u32>,
    }
    impl EvaluationView for View<'_> {}
    impl MetadataView for View<'_> {
        fn text(&self, f: TextField) -> Fact<&str> {
            match f {
                TextField::Event => self.event,
                TextField::Site => self.site,
                _ => Fact::Missing,
            }
        }
        fn number(&self, f: NumberField) -> Fact<u32> {
            if f == NumberField::Year {
                self.year
            } else {
                Fact::Missing
            }
        }
    }
    fn text(f: TextField, v: &str) -> Expr<RecordAtom> {
        Expr::atom(RecordAtom::Metadata(MetadataAtom::Text {
            field: f,
            mode: TextMatch::Exact,
            value: v.into(),
        }))
    }
    fn missing(f: Field) -> Expr<RecordAtom> {
        Expr::atom(RecordAtom::Metadata(MetadataAtom::Missing(f)))
    }
    #[test]
    fn cached_material_leaves_match_uncached_special_transitions() {
        let m = |condition| Expr::atom(BoardAtom::Material(condition));
        let count = m(MaterialCondition {
            white: SideMaterial {
                pawns: Some(Count::exactly(1)),
                ..Default::default()
            },
            ..Default::default()
        });
        let shape = m(MaterialCondition {
            white: SideMaterial {
                pawn_flags: PawnFlags {
                    passed: Some(true),
                    ..Default::default()
                },
                ..Default::default()
            },
            ..Default::default()
        });
        let cases = [
            ("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", vec![(36, 43)]),
            ("4k3/P7/8/8/8/8/8/4K3 w - - 0 1", vec![(48, 56)]),
            (
                "4k3/8/8/8/8/8/P7/4K2R w K - 0 1",
                vec![(8, 16), (60, 52), (4, 7)],
            ),
            (
                "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
                vec![
                    (6, 21),
                    (62, 45),
                    (21, 6),
                    (45, 62),
                    (12, 28),
                    (51, 35),
                    (28, 35),
                ],
            ),
        ];
        for (fen, line) in cases {
            let mut b = gigachess::fen::parse_fen(fen).unwrap();
            // Include a changing ordinary board leaf to catch accidental
            // reuse of a complete mixed Boolean expression.
            let fragment = Expr::atom(BoardAtom::Exact(ExactPosition::from_board(&b)));
            let e = count.clone().and(fragment).or(shape.clone().negate());
            let compiled = CompiledBoard::new(&e).unwrap();
            let mut cache = vec![MaterialCache::default(); compiled.3];
            let mut epochs = MaterialEpochs::default();
            for (from, to) in line {
                assert_eq!(
                    compiled.holds_cached(&b, &mut cache, epochs),
                    compiled.holds(&b)
                );
                assert_eq!(
                    compiled.future_impossible_cached(&b, &mut cache, epochs),
                    compiled.future_impossible(&b)
                );
                let mv = b
                    .legal_moves()
                    .iter()
                    .find(|m| (m.from().index() as u8) == from && (m.to().index() as u8) == to)
                    .copied()
                    .unwrap();
                epochs.advance(&b, mv.word());
                b.play_checkered(mv).unwrap();
            }
            assert_eq!(
                compiled.holds_cached(&b, &mut cache, epochs),
                compiled.holds(&b)
            );
        }
    }

    #[test]
    fn material_pruning_is_conservative_under_boolean_and_promotion() {
        let b = gigachess::fen::parse_fen("4k3/P7/8/8/8/8/8/4K3 w - - 0 1").unwrap();
        let m = |n| {
            Expr::atom(BoardAtom::Material(MaterialCondition {
                white: SideMaterial {
                    queens: Some(Count::exactly(n)),
                    ..Default::default()
                },
                ..Default::default()
            }))
        };
        assert!(!CompiledBoard::new(&m(1)).unwrap().future_impossible(&b));
        assert!(CompiledBoard::new(&m(2)).unwrap().future_impossible(&b));
        assert!(
            !CompiledBoard::new(&m(2).negate())
                .unwrap()
                .future_impossible(&b)
        );
        assert!(
            !CompiledBoard::new(&m(2).or(m(1)))
                .unwrap()
                .future_impossible(&b)
        );
        assert!(
            CompiledBoard::new(&m(2).and(m(1)))
                .unwrap()
                .future_impossible(&b)
        );
        let w = Window::new(1, 40, 1, MoveNumbering::Relative, VariationScope::Mainline).unwrap();
        let exists = Expr::atom(RecordAtom::Exists(PositionSearch::new(m(2), w).unwrap()));
        let query = Query::new(exists.negate());
        let plan = ReplayPlan::new(&query, &Caps).unwrap();
        let mut state = plan.state();
        state
            .observe(
                &b,
                MoveLabels::new(&b),
                OccurrenceRef {
                    game: GameId(1),
                    variation: &[],
                    ply: 0,
                    next: Some(1),
                },
            )
            .unwrap();
        assert!(state.decided());
        let view = View {
            event: Fact::Missing,
            site: Fact::Missing,
            year: Fact::Missing,
        };
        assert_eq!(
            state.finish(&view, &mut String::new()).unwrap().0,
            Truth::Yes
        );
        state.reset();
        assert!(!state.decided());
        let w = Window::new(
            1,
            40,
            1,
            MoveNumbering::Relative,
            VariationScope::AllVariations,
        )
        .unwrap();
        let query = Query::new(Expr::atom(RecordAtom::Exists(
            PositionSearch::new(m(2), w).unwrap(),
        )));
        let plan = ReplayPlan::new(&query, &Caps).unwrap();
        let mut state = plan.state();
        state
            .observe(
                &b,
                MoveLabels::new(&b),
                OccurrenceRef {
                    game: GameId(1),
                    variation: &[],
                    ply: 0,
                    next: Some(1),
                },
            )
            .unwrap();
        assert!(
            !state.decided(),
            "a shared variation scan must not suppress sibling evidence"
        );
    }

    #[test]
    fn exact_explorer_projection_and_cursor_binding() {
        struct Facts(Option<Score>, Option<u32>, Option<u32>);
        impl EvaluationView for Facts {}
        impl MetadataView for Facts {
            fn text(&self, _: TextField) -> Fact<&str> {
                Fact::Missing
            }
            fn number(&self, _: NumberField) -> Fact<u32> {
                Fact::Unsupported
            }
            fn rating(&self, side: PlayerSide, kind: RatingKind) -> Fact<u32> {
                if kind != RatingKind::ELO {
                    return Fact::Unsupported;
                }
                match side {
                    PlayerSide::White => self.1,
                    PlayerSide::Black => self.2,
                }
                .map_or(Fact::Missing, Fact::Value)
            }
            fn score(&self) -> Fact<Score> {
                self.0.map_or(Fact::Missing, Fact::Value)
            }
        }
        let target = ExactPosition::from_board(&Board::startpos());
        let other = ExactPosition::from_board(
            &gigachess::fen::parse_fen("4k3/8/8/8/8/8/8/4K3 w - - 0 1").unwrap(),
        );
        let snap = Snapshot {
            source: [4; 16],
            generation: 2,
        };
        let q = Query::new(Expr::True).with_sort(Sort::WhiteEloDescending);
        let req = PageRequest::new(1).unwrap().with_total();
        let mut e = ExplorerCollector::new(snap, &q, &target, &req, &Caps).unwrap();
        e.push(
            GameId(1),
            0,
            Some(12),
            &Facts(Some(Score::BothLost), Some(2000), None),
        )
        .unwrap();
        e.push(
            GameId(2),
            0,
            Some(12),
            &Facts(Some(Score::WhiteWin), Some(2100), Some(2200)),
        )
        .unwrap();
        e.push(GameId(3), 0, None, &Facts(None, None, Some(2300)))
            .unwrap();
        let p = e.finish().unwrap();
        assert_eq!(p.total, 3);
        assert_eq!(p.page.exact_total, Some(3));
        assert_eq!(p.page.ids, vec![GameId(2)]);
        let v = &p.continuations[&Some(12)];
        assert_eq!(
            (
                v.count,
                v.both_lost,
                v.white_wins,
                v.rating_sum,
                v.rating_count
            ),
            (2, 1, 1, [4100, 2200], [2, 1])
        );
        assert_eq!(p.continuations[&None].unscored, 1);
        let req = PageRequest::new(1).unwrap().after(p.page.next.unwrap());
        assert!(matches!(
            ExplorerCollector::new(snap, &q, &other, &req, &Caps),
            Err(QueryError::CursorQueryMismatch)
        ));
        assert!(matches!(
            PageCollector::new(snap, &q, &req),
            Err(QueryError::CursorQueryMismatch)
        ));
        assert!(matches!(
            ExplorerCollector::new(
                Snapshot {
                    generation: 3,
                    ..snap
                },
                &q,
                &target,
                &req,
                &Caps
            ),
            Err(QueryError::StaleCursor)
        ));
        let mut next = ExplorerCollector::new(snap, &q, &target, &req, &Caps).unwrap();
        next.push(
            GameId(1),
            0,
            Some(12),
            &Facts(Some(Score::BothLost), Some(2000), None),
        )
        .unwrap();
        next.push(
            GameId(2),
            0,
            Some(12),
            &Facts(Some(Score::WhiteWin), Some(2100), Some(2200)),
        )
        .unwrap();
        next.push(GameId(3), 0, None, &Facts(None, None, Some(2300)))
            .unwrap();
        let next = next.finish().unwrap();
        assert_eq!(next.page.ids, vec![GameId(1)]);
        assert_eq!(next.total, p.total);
        assert_eq!(next.continuations, p.continuations);
    }

    #[test]
    fn portable_rating_and_eco_ranges() {
        struct Header(Fact<u32>, Fact<u32>, Fact<EcoCode>);
        impl EvaluationView for Header {}
        impl MetadataView for Header {
            fn text(&self, _: TextField) -> Fact<&str> {
                Fact::Missing
            }
            fn number(&self, _: NumberField) -> Fact<u32> {
                Fact::Unsupported
            }
            fn rating(&self, side: PlayerSide, kind: RatingKind) -> Fact<u32> {
                if kind != RatingKind::ELO {
                    return Fact::Unsupported;
                }
                match side {
                    PlayerSide::White => self.0,
                    PlayerSide::Black => self.1,
                }
            }
            fn eco_code(&self) -> Fact<EcoCode> {
                self.2
            }
        }
        let code = |code, sub: Option<u8>| EcoCode {
            code,
            extension: sub.map(|subdivision| EcoExtension {
                scheme: EcoScheme::ChessBase,
                subdivision,
            }),
        };
        let mean = MetadataAtom::RatingPair {
            relation: RatingRelation::Mean,
            range: Range::at_least(2400),
        };
        let gap = MetadataAtom::RatingPair {
            relation: RatingRelation::WhiteMinusBlack,
            range: Range::new(-2, -2),
        };
        let abs = MetadataAtom::RatingPair {
            relation: RatingRelation::AbsoluteDifference,
            range: Range::new(2, 2),
        };
        let eco = MetadataAtom::EcoRange(EcoRange {
            from: code(120, Some(3)),
            to: code(120, Some(7)),
        });
        let eval = |atom: MetadataAtom, h: &Header, negate: bool| {
            let e = Expr::atom(RecordAtom::Metadata(atom));
            let q = Query::new(if negate { e.negate() } else { e });
            CompiledMetadata::new(&q, &Caps)
                .unwrap()
                .evaluate(h, &mut String::new())
        };
        let h = Header(
            Fact::Value(2399),
            Fact::Value(2400),
            Fact::Value(code(120, None)),
        );
        assert_eq!(eval(mean.clone(), &h, false), Ok(Truth::No));
        assert_eq!(eval(eco.clone(), &h, false), Ok(Truth::Unknown));
        assert_eq!(eval(eco.clone(), &h, true), Ok(Truth::Unknown));
        let h = Header(
            Fact::Value(2399),
            Fact::Value(2401),
            Fact::Value(code(120, Some(3))),
        );
        for a in [mean.clone(), gap, abs, eco.clone()] {
            assert_eq!(eval(a, &h, false), Ok(Truth::Yes));
        }
        let h = Header(
            Fact::Missing,
            Fact::Value(4800),
            Fact::Value(code(120, Some(128))),
        );
        assert_eq!(eval(mean.clone(), &h, true), Ok(Truth::Unknown));
        assert!(matches!(
            eval(eco, &h, false),
            Err(QueryError::Undecodable(_))
        ));
        let h = Header(Fact::Missing, Fact::Undecodable, Fact::Missing);
        assert!(matches!(
            eval(mean.clone(), &h, true),
            Err(QueryError::Undecodable(_))
        ));
        let q = Query::new(Expr::atom(RecordAtom::Metadata(mean)));
        assert!(q.references(Field::Rating(PlayerSide::White, RatingKind::ELO)));
        assert!(q.references(Field::Rating(PlayerSide::Black, RatingKind::ELO)));
        assert!(!q.references(Field::EcoCode));
        struct OneRating;
        impl Capabilities for OneRating {
            fn field(&self, f: Field) -> bool {
                f != Field::Rating(PlayerSide::Black, RatingKind::ELO)
            }
            fn eligibility(&self, _: Eligibility) -> bool {
                true
            }
            fn sort(&self, _: Sort) -> bool {
                true
            }
            fn record_atom(&self, _: &RecordAtom) -> bool {
                true
            }
            fn projection(&self, _: Projection) -> bool {
                true
            }
        }
        assert!(matches!(
            ReplayPlan::new(&q, &OneRating),
            Err(QueryError::Unsupported(_))
        ));
    }
    #[test]
    fn typed_dates_and_scores() {
        let d = |y, m, day| PartialDate {
            year: y,
            month: m,
            day,
        };
        let feb = DateRange {
            from: Some(d(2024, Some(2), Some(1))),
            to: Some(d(2024, Some(2), Some(29))),
        };
        assert_eq!(date_matches(d(2024, Some(2), None), feb), Ok(Truth::Yes));
        assert_eq!(date_matches(d(2024, None, None), feb), Ok(Truth::Unknown));
        assert_eq!(date_matches(d(2024, Some(3), None), feb), Ok(Truth::No));
        assert_eq!(date_fact(Some(2023), Some(2), Some(29)), Fact::Undecodable);
        assert_eq!(date_fact(None, None, None), Fact::Missing);
        assert!(
            Query::new(Expr::atom(RecordAtom::Metadata(MetadataAtom::Date(
                DateRange::default()
            ))))
            .validate()
            .is_err()
        );
        struct Typed;
        impl EvaluationView for Typed {}
        impl MetadataView for Typed {
            fn text(&self, _: TextField) -> Fact<&str> {
                Fact::Missing
            }
            fn number(&self, _: NumberField) -> Fact<u32> {
                Fact::Missing
            }
            fn score(&self) -> Fact<Score> {
                Fact::Value(Score::BothLost)
            }
            fn time_controls(&self) -> Fact<TimeControls> {
                Fact::Value(
                    TimeControls::single(TimeControl::Rapid)
                        .union(TimeControls::single(TimeControl::Blitz)),
                )
            }
        }
        let test = |m| {
            CompiledMetadata::new(&Query::new(Expr::atom(RecordAtom::Metadata(m))), &Caps)
                .unwrap()
                .evaluate(&Typed, &mut String::new())
        };
        assert_eq!(test(MetadataAtom::Score(Score::BothLost)), Ok(Truth::Yes));
        assert_eq!(test(MetadataAtom::Score(Score::Draw)), Ok(Truth::No));
        assert_eq!(
            test(MetadataAtom::TimeControl(TimeControl::Rapid)),
            Ok(Truth::Yes)
        );
        assert_eq!(
            test(MetadataAtom::TimeControl(TimeControl::Blitz)),
            Ok(Truth::Yes)
        );
        assert_eq!(
            test(MetadataAtom::TimeControl(TimeControl::Classical)),
            Ok(Truth::No)
        );
    }
    #[test]
    fn metadata_boolean_missing_and_preflight() {
        let event = text(TextField::Event, "Zürich");
        let site = text(TextField::Site, "Paris");
        let eval = |e: Expr<RecordAtom>, v: &View| {
            CompiledMetadata::new(&Query::new(e), &Caps)
                .unwrap()
                .evaluate(v, &mut String::new())
        };
        let v = View {
            event: Fact::Value("ZURICH"),
            site: Fact::Missing,
            year: Fact::Missing,
        };
        assert_eq!(
            eval(event.clone().and(site.clone()), &v),
            Ok(Truth::Unknown)
        );
        assert_eq!(eval(event.clone().or(site.clone()), &v), Ok(Truth::Yes));
        assert_eq!(eval(site.clone().negate(), &v), Ok(Truth::Unknown));
        assert_eq!(
            eval(event.clone().and(missing(Field::Text(TextField::Site))), &v),
            Ok(Truth::Yes)
        );
        let v = View {
            site: Fact::Value("Zürich"),
            event: Fact::Value("Paris"),
            year: Fact::Missing,
        };
        assert_eq!(eval(event.clone(), &v), Ok(Truth::No));
        assert_eq!(eval(site, &v), Ok(Truth::No));
        let v = View {
            site: Fact::Undecodable,
            ..v
        };
        assert!(matches!(
            eval(missing(Field::Text(TextField::Site)), &v),
            Err(QueryError::Undecodable(_))
        ));
        let hidden = Query::new(Expr::True.or(text(TextField::Round, "1")));
        assert!(matches!(
            CompiledMetadata::new(&hidden, &Caps),
            Err(QueryError::Unsupported(_))
        ));
        let invalid = Query::new(Expr::False.and(text(TextField::Event, " ")));
        assert!(matches!(
            CompiledMetadata::new(&invalid, &Caps),
            Err(QueryError::Invalid(_))
        ));
        let mut deep = Expr::True;
        for _ in 0..33 {
            deep = deep.negate();
        }
        assert_eq!(Query::new(deep).validate(), Err(QueryError::ResourceLimit));
    }
    #[test]
    fn independent_and_simultaneous_position_conditions_differ() {
        // White rook is present on one board, zero white pawns on the other.
        let boards = [
            gigachess::fen::parse_fen("4k3/8/8/8/8/8/P7/R3K3 w - - 0 1").unwrap(),
            gigachess::fen::parse_fen("4k3/8/8/8/8/8/8/4K3 w - - 0 1").unwrap(),
        ];
        let rook = Expr::atom(BoardAtom::RoleCount {
            color: Color::White,
            role: Role::Rook,
            min: 1,
            max: 1,
        });
        let pawnless = Expr::atom(BoardAtom::PawnMask {
            color: Color::White,
            mask: 0,
        });
        let a = CompiledBoard::new(&rook).unwrap();
        let b = CompiledBoard::new(&pawnless).unwrap();
        assert!(boards.iter().any(|x| a.holds(x)) && boards.iter().any(|x| b.holds(x)));
        let together = CompiledBoard::new(&rook.clone().and(pawnless)).unwrap();
        assert!(!boards.iter().any(|x| together.holds(x)));
        let not_rook = CompiledBoard::new(&rook.negate()).unwrap();
        assert!(boards.iter().any(|x| not_rook.holds(x)));
        assert!(boards.iter().any(|x| a.holds(x)));
    }

    #[test]
    fn replay_clauses_independent_simultaneous_negative_and_branch_witnesses() {
        let boards = [
            gigachess::fen::parse_fen("4k3/8/8/8/8/8/P7/R3K3 w - - 0 1").unwrap(),
            gigachess::fen::parse_fen("4k3/8/8/8/8/8/8/4K3 b - - 0 1").unwrap(),
        ];
        let w = Window::new(
            1,
            40,
            1,
            MoveNumbering::Relative,
            VariationScope::AllVariations,
        )
        .unwrap();
        let rook = Expr::atom(BoardAtom::RoleCount {
            color: Color::White,
            role: Role::Rook,
            min: 1,
            max: 1,
        });
        let pawnless = Expr::atom(BoardAtom::PawnMask {
            color: Color::White,
            mask: 0,
        });
        let exists = |expression| {
            Expr::atom(RecordAtom::Exists(
                PositionSearch::new(expression, w).unwrap(),
            ))
        };
        let view = View {
            event: Fact::Missing,
            site: Fact::Missing,
            year: Fact::Missing,
        };
        let labels = MoveLabels::new(&boards[0]);
        let mut scratch = String::new();
        let query = Query::new(exists(rook.clone()).and(exists(pawnless.clone())))
            .with_projection(Projection::AllWitnesses);
        let plan = ReplayPlan::new(&query, &Caps).unwrap();
        let mut state = plan.state();
        let ep = |ply, next| OccurrenceRef {
            game: GameId(1),
            variation: &[],
            ply,
            next,
        };
        state.observe(&boards[0], labels, ep(0, Some(10))).unwrap();
        let mut prefix = Vec::new();
        state.save_prefix(&mut prefix);
        state.observe(&boards[1], labels, ep(1, None)).unwrap();
        state.restore_prefix(&prefix).unwrap();
        state
            .branch_root(OccurrenceRef {
                game: GameId(1),
                variation: &[0, 0],
                ply: 0,
                next: Some(11),
            })
            .unwrap();
        let (truth, hits) = state.finish(&view, &mut scratch).unwrap();
        assert_eq!(truth, Truth::Yes);
        assert_eq!(
            hits.iter()
                .map(|h| (h.clause, h.ply, h.variation.clone(), h.next))
                .collect::<Vec<_>>(),
            vec![
                (0, 0, vec![], Some(10)),
                (1, 1, vec![], None),
                (0, 0, vec![0, 0], Some(11))
            ]
        );
        assert!(hits.iter().all(|h| h.borrowed().well_formed()));
        for (expression, expected) in [
            (exists(rook.clone().and(pawnless)), Truth::No),
            (exists(rook.clone()).negate(), Truth::No),
            (exists(rook.negate()), Truth::Yes),
        ] {
            let q = Query::new(expression);
            let p = ReplayPlan::new(&q, &Caps).unwrap();
            let mut s = p.state();
            for (i, b) in boards.iter().enumerate() {
                s.observe(b, labels, ep(i as u32, None)).unwrap();
            }
            assert_eq!(s.finish(&view, &mut scratch).unwrap().0, expected);
        }
        assert!(matches!(
            ReplayPlan::new(&query, &MainlineCaps),
            Err(QueryError::Unsupported(_))
        ));
        state.reset();
        assert_eq!(
            state.finish(&view, &mut scratch).unwrap(),
            (Truth::No, &[][..])
        );
        let black = gigachess::fen::parse_fen("4k3/8/8/8/8/8/8/4K3 b - - 0 17").unwrap();
        let labels = MoveLabels::new(&black);
        assert_eq!(
            (0..5)
                .map(|p| labels.at(p, MoveNumbering::Fen))
                .collect::<Vec<_>>(),
            vec![17, 17, 18, 18, 19]
        );
        assert_eq!(
            (0..5)
                .map(|p| labels.at(p, MoveNumbering::Relative))
                .collect::<Vec<_>>(),
            vec![1, 1, 2, 2, 3]
        );
    }

    #[test]
    fn exact_identity_and_occurrence_do_not_saturate_at_255() {
        let parse = |fen| gigachess::fen::parse_fen(fen).unwrap();
        let rights = parse("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1");
        let no_rights = parse("r3k2r/8/8/8/8/8/8/R3K2R w - - 0 1");
        assert!(!ExactPosition::from_board(&rights).holds(&no_rights));
        let target = ExactPosition::from_board(&rights);
        let query = Query::new(Expr::True);
        let snapshot = Snapshot {
            source: [19; 16],
            generation: 7,
        };
        let request = PageRequest::new(1).unwrap();
        let mut collector = ExplorerCollector::new_mode(
            snapshot,
            &query,
            &target,
            &request,
            &Caps,
            ExplorerOutput::Rows,
        )
        .unwrap();
        let view = View {
            event: Fact::Missing,
            site: Fact::Missing,
            year: Fact::Missing,
        };
        // Native traversal has already established the first occurrence.
        // The collector and portable result must not truncate its coordinate.
        collector.push(GameId(19), 513, None, &view).unwrap();
        let result = collector.finish().unwrap();
        assert_eq!(result.rows[0].ply, 513);
        assert_eq!(result.rows[0].next, None);
    }

    #[test]
    fn exact_positions_and_terminal_share_replay() {
        let parse = |fen| gigachess::fen::parse_fen(fen).unwrap();
        let a = parse("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 12");
        let b = parse("4k3/8/8/3pP3/8/8/8/4K3 w - d6 4 19");
        let c = parse("4k3/8/8/3pP3/8/8/8/4K3 w - - 0 12");
        let exact = ExactPosition::from_board(&a);
        assert_eq!(exact, ExactPosition::from_board(&b));
        assert_ne!(exact, ExactPosition::from_board(&c));
        let atom = Expr::atom(BoardAtom::Exact(exact));
        let compiled = CompiledBoard::new(&atom).unwrap();
        assert!(compiled.needs_checkers() && compiled.holds(&b) && !compiled.holds(&c));
        let no_ep = parse("4k3/8/8/3p4/8/8/8/4K3 w - - 0 12");
        let irrelevant = parse("4k3/8/8/3p4/8/8/8/4K3 w - d6 0 12");
        assert_eq!(
            ExactPosition::from_board(&no_ep),
            ExactPosition::from_board(&irrelevant)
        );
        let query = Query::new(Expr::atom(RecordAtom::Terminal(
            chessdb::metadata::Ending::Mate,
        )));
        let plan = ReplayPlan::new(&query, &Caps).unwrap();
        let mut state = plan.state();
        assert!(plan.needs_replay() && plan.needs_checkers() && !state.decided());
        let mate = parse("7k/6Q1/6K1/8/8/8/8/8 b - - 0 1");
        let view = View {
            event: Fact::Missing,
            site: Fact::Missing,
            year: Fact::Missing,
        };
        state
            .observe(
                &mate,
                MoveLabels::new(&mate),
                OccurrenceRef {
                    game: GameId(1),
                    variation: &[],
                    ply: 0,
                    next: None,
                },
            )
            .unwrap();
        assert!(state.decided());
        assert_eq!(
            state.finish(&view, &mut String::new()).unwrap().0,
            Truth::Yes
        );
        state.reset();
        state
            .observe(
                &no_ep,
                MoveLabels::new(&no_ep),
                OccurrenceRef {
                    game: GameId(1),
                    variation: &[],
                    ply: 0,
                    next: None,
                },
            )
            .unwrap();
        assert_eq!(
            state.finish(&view, &mut String::new()).unwrap().0,
            Truth::No
        );
    }
    #[test]
    fn header_decision_preserves_missing_and_decode_errors() {
        let w = Window::new(1, 2, 1, MoveNumbering::Relative, VariationScope::Mainline).unwrap();
        let ex = Expr::atom(RecordAtom::Exists(
            PositionSearch::new(Expr::True, w).unwrap(),
        ));
        let site = text(TextField::Site, "Paris");
        let view = View {
            event: Fact::Missing,
            site: Fact::Value("Rome"),
            year: Fact::Missing,
        };
        let mut scratch = String::new();
        let plan = ReplayPlan::new(&Query::new(site.clone().and(ex.clone())), &Caps).unwrap();
        assert_eq!(plan.header_decision(&view, &mut scratch), Some(false));
        let plan =
            ReplayPlan::new(&Query::new(site.clone().negate().or(ex.clone())), &Caps).unwrap();
        assert_eq!(plan.header_decision(&view, &mut scratch), Some(true));
        let absent = View {
            site: Fact::Missing,
            ..view
        };
        assert_eq!(plan.header_decision(&absent, &mut scratch), None);
        let bad = View {
            site: Fact::Undecodable,
            ..absent
        };
        assert_eq!(plan.header_decision(&bad, &mut scratch), None);
        let labels = MoveLabels::new(&Board::startpos());
        let plan = ReplayPlan::new(&Query::new(ex), &Caps).unwrap();
        let state = plan.state();
        assert!(!state.line_exhausted(labels, 4, false));
        assert!(state.line_exhausted(labels, 5, false));
    }
    #[test]
    fn windows_and_branch_prefix_are_local() {
        let w = Window::new(
            2,
            3,
            2,
            MoveNumbering::Relative,
            VariationScope::AllVariations,
        )
        .unwrap();
        let mut state = Persistence::default();
        assert_eq!(state.observe(w, 0, 1, true), None);
        assert_eq!(state.observe(w, 1, 2, true), None);
        let prefix = state;
        assert_eq!(state.observe(w, 2, 2, true), Some(1));
        assert_eq!(state.observe(w, 3, 4, true), None);
        let mut sibling = prefix;
        assert_eq!(sibling.observe(w, 2, 2, false), None);
        assert_eq!(sibling.observe(w, 3, 3, true), None);
        assert_eq!(sibling.observe(w, 4, 3, true), Some(3));
        assert_eq!(sibling.observe(w, 7, 3, true), None);
    }
    #[test]
    fn resume_bound_is_only_for_count_free_id_pages() {
        let q = Query::new(Expr::True);
        let snapshot = Snapshot {
            source: [3; 16],
            generation: 1,
        };
        let request = PageRequest::new(1).unwrap();
        let view = View {
            event: Fact::Missing,
            site: Fact::Missing,
            year: Fact::Missing,
        };
        let mut collector = PageCollector::new(snapshot, &q, &request).unwrap();
        collector.push(GameId(1), &view).unwrap();
        collector.push(GameId(2), &view).unwrap();
        let cursor = collector.finish().unwrap().next.unwrap();
        let request = PageRequest::new(1).unwrap().after(cursor.clone());
        assert_eq!(
            PageCollector::new(snapshot, &q, &request)
                .unwrap()
                .ordered_resume_after(),
            Some(GameId(1))
        );
        let only = PageRequest::count_only();
        assert!(only.wants_total());
        let mut count = PageCollector::new(snapshot, &q, &only).unwrap();
        count.push(GameId(1), &view).unwrap();
        count.push(GameId(2), &view).unwrap();
        let page = count.finish().unwrap();
        assert_eq!(page.exact_total, Some(2));
        assert!(page.ids.is_empty() && page.next.is_none());
        assert!(matches!(
            PageCollector::new(snapshot, &q, &PageRequest::count_only().after(cursor)),
            Err(QueryError::Invalid(_))
        ));
        let counted = request.with_total();
        assert_eq!(
            PageCollector::new(snapshot, &q, &counted)
                .unwrap()
                .ordered_resume_after(),
            None
        );
    }
    #[test]
    fn ordered_pages_missing_last_snapshot_and_query_bound() {
        let q = Query::new(Expr::True).with_sort(Sort::YearDescending);
        let snap = Snapshot {
            source: [1; 16],
            generation: 2,
        };
        let request = PageRequest::new(2).unwrap().with_total();
        let mut p = PageCollector::new(snap, &q, &request).unwrap();
        let rows = [
            (4, Fact::Missing),
            (3, Fact::Value(2025)),
            (2, Fact::Value(2025)),
            (1, Fact::Value(1999)),
        ];
        for (id, year) in rows {
            p.push(
                GameId(id),
                &View {
                    event: Fact::Missing,
                    site: Fact::Missing,
                    year,
                },
            )
            .unwrap();
        }
        let page = p.finish().unwrap();
        assert_eq!(page.ids, vec![GameId(2), GameId(3)]);
        assert_eq!(page.exact_total, Some(4));
        let request = PageRequest::new(3)
            .unwrap()
            .after(page.next.unwrap())
            .with_total();
        assert!(matches!(
            PageCollector::new(
                Snapshot {
                    generation: 3,
                    ..snap
                },
                &q,
                &request
            ),
            Err(QueryError::StaleCursor)
        ));
        assert!(matches!(
            PageCollector::new(snap, &q.clone().with_sort(Sort::Id), &request),
            Err(QueryError::CursorQueryMismatch)
        ));
        let mut p = PageCollector::new(snap, &q, &request).unwrap();
        for (id, year) in rows {
            p.push(
                GameId(id),
                &View {
                    event: Fact::Missing,
                    site: Fact::Missing,
                    year,
                },
            )
            .unwrap();
        }
        assert_eq!(
            p.finish().unwrap(),
            Page {
                ids: vec![GameId(1), GameId(4)],
                next: None,
                exact_total: Some(4)
            }
        );
        assert_eq!(
            Cancellation(Some(&|| true)).check(),
            Err(QueryError::Cancelled)
        );
    }
}
