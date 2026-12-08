//! Optional generic record evaluation; drivers may compile their own plans.
use super::*;

#[derive(Clone, Debug)]
enum MetadataOp {
    Text(TextField, Needle),
    Number(NumberField, Option<u32>, Option<u32>),
    Date(crate::metadata::CompiledDateRange),
    EventDate(crate::metadata::CompiledDateRange),
    Rating(PlayerSide, RatingKind, Option<u32>, Option<u32>),
    ReportedCount(CountUnit, Option<u32>, Option<u32>),
    RatingPair(RatingRelation, Range),
    EcoRange(EcoRange),
    Score(Score),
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
        if query.projection != Projection::Ids {
            return Err(QueryError::Unsupported("metadata projection"));
        }
        Ok(Self(query.expression.compile(&mut |a| {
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
            MetadataAtom::Date(r) => Self::Date(crate::metadata::CompiledDateRange::new(*r)?),
            MetadataAtom::EventDate(r) => {
                Self::EventDate(crate::metadata::CompiledDateRange::new(*r)?)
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
            MetadataAtom::TimeControl(t) => Self::TimeControl(*t),
            MetadataAtom::Missing(f) => Self::Presence(*f, false),
            MetadataAtom::Present(f) => Self::Presence(*f, true),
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
            Self::Presence(Field::TimeControl, p) => presence(view.time_controls(), *p),
            Self::Presence(Field::Text(f), p) => presence(view.text(*f), *p),
            Self::Presence(Field::Number(f), p) => presence(view.number(*f), *p),
        }
    }
}

#[derive(Clone, Debug)]
enum ReplayOp {
    Annotation(crate::annotation::Compiled),
    Metadata(MetadataOp),
    Exists(usize),
    Terminal(crate::metadata::Ending),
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
                    if !caps.annotation(a) {
                        return Err(QueryError::Unsupported("annotation predicate/scope"));
                    }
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
            })
        }
        let mut clauses = Vec::new();
        let mut terminal = false;
        let expression = compile(&query.expression, caps, true, &mut clauses, &mut terminal)?;
        Ok(Self {
            expression,
            clauses,
            projection: query.projection,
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
        if c.window.scope != VariationScope::Mainline {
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
            .any(|c| c.window.scope == VariationScope::AllVariations && c.board.needs_checkers())
    }
    pub fn needs_variations(&self) -> bool {
        self.clauses
            .iter()
            .any(|c| c.window.scope == VariationScope::AllVariations)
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
        view: &impl MetadataView,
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
                    let start = if c.window.numbering == MoveNumbering::Relative {
                        1
                    } else {
                        u32::from(fen)
                    };
                    u32::from(c.window.last) < start
                        || (u32::from(c.window.last) < start + labels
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
    ending: Option<crate::metadata::Ending>,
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
                    && c.window.scope == VariationScope::AllVariations))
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
            (variation && c.window.scope == VariationScope::Mainline)
                || self.impossible[i]
                || (self.found[i] && !self.needs_more_witnesses(i))
                || labels.at(ply, c.window.numbering) > u32::from(c.window.last)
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
            use crate::metadata::Ending;
            self.ending = Some(match (board.in_check(), board.count_legal_moves() == 0) {
                (true, true) => Ending::Mate,
                (true, false) => Ending::Check,
                (false, true) => Ending::Stalemate,
                (false, false) => Ending::Other,
            });
        }
        for i in 0..self.plan.clauses.len() {
            let clause = &self.plan.clauses[i];
            if !endpoint.variation.is_empty() && clause.window.scope == VariationScope::Mainline {
                continue;
            }
            if self.impossible[i] || (self.found[i] && !self.needs_more_witnesses(i)) {
                continue;
            }
            let label = labels.at(endpoint.ply, clause.window.numbering);
            let matched = label >= u32::from(clause.window.first)
                && label <= u32::from(clause.window.last)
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
            if clause.window.scope == VariationScope::Mainline {
                continue;
            }
            let run = self.runs[i];
            if run.last_ply == Some(endpoint.ply) && run.run >= clause.window.length {
                self.hit(i, endpoint, run.start)?;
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
        view: &impl MetadataView,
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
                Field::Number(NumberField::WhiteElo),
                Field::Number(NumberField::BlackElo),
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
    pub fn finish(self) -> ExplorerPage {
        let snapshot = self.page.snapshot;
        let total = self.page.total;
        let (page, rows) = self.page.finish();
        ExplorerPage {
            rows,
            snapshot,
            total,
            continuations: self.continuations,
            page,
        }
    }
}
