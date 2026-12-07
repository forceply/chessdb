//! Experimental typed native query contracts. No database layout or replay
//! engine here. Query construction and execution share one typed model.
use crate::matcher;
pub use crate::material::{Count, MaterialCondition, PawnFlags, SideMaterial};
pub use crate::metadata::{DateRange, EcoCode, EcoRange, PartialDate, Range, TimeControl};
use crate::text::{Needle, TextMatch, fold_into};
use crate::{Fragment, GameId, MoveNumbering, OccurrenceRef};
pub use crate::{annotation, events};
use gigachess::{Board, Color, Role};
use std::collections::BTreeMap;

#[path = "query_cursor.rs"]
mod cursor_codec;
pub use cursor_codec::CURSOR_WIRE_MAX_BYTES;

#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum QueryError {
    Invalid(&'static str),
    Unsupported(&'static str),
    Undecodable(&'static str),
    Cancelled,
    StaleCursor,
    CursorQueryMismatch,
    SnapshotConflict,
    ResourceLimit,
    Backend(&'static str),
}
impl std::fmt::Display for QueryError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{self:?}")
    }
}
impl std::error::Error for QueryError {}
pub type Result<T> = std::result::Result<T, QueryError>;

/// Strong Kleene logic: missing data does not turn into a positive match
/// under negation. Only Yes selects a record. Explicit Missing tests absence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Truth {
    No,
    Yes,
    Unknown,
}
impl Truth {
    pub fn known(b: bool) -> Self {
        if b { Self::Yes } else { Self::No }
    }
    pub fn negate(self) -> Self {
        match self {
            Self::No => Self::Yes,
            Self::Yes => Self::No,
            Self::Unknown => Self::Unknown,
        }
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum Expr<A> {
    True,
    False,
    Atom(A),
    All(Vec<Self>),
    Any(Vec<Self>),
    Not(Box<Self>),
}
impl<A> Expr<A> {
    pub fn atom(a: A) -> Self {
        Self::Atom(a)
    }
    pub fn and(self, other: Self) -> Self {
        Self::All(vec![self, other])
    }
    pub fn or(self, other: Self) -> Self {
        Self::Any(vec![self, other])
    }
    pub fn negate(self) -> Self {
        Self::Not(Box::new(self))
    }
    /// Validate every leaf, even those hidden by Boolean short-circuiting.
    /// Bound depth and total nodes before recursive compilation/evaluation.
    pub fn validate(&self, mut leaf: impl FnMut(&A) -> Result<()>) -> Result<()> {
        fn walk<A>(
            x: &Expr<A>,
            depth: usize,
            n: &mut usize,
            leaf: &mut impl FnMut(&A) -> Result<()>,
        ) -> Result<()> {
            *n += 1;
            if depth > 32 || *n > 4096 {
                return Err(QueryError::ResourceLimit);
            }
            match x {
                Expr::Atom(a) => leaf(a),
                Expr::All(v) | Expr::Any(v) => {
                    if v.is_empty() {
                        return Err(QueryError::Invalid("empty Boolean group"));
                    }
                    for child in v {
                        walk(child, depth + 1, n, leaf)?;
                    }
                    Ok(())
                }
                Expr::Not(a) => walk(a, depth + 1, n, leaf),
                _ => Ok(()),
            }
        }
        walk(self, 0, &mut 0, &mut leaf)
    }
    fn compile<B>(&self, f: &mut impl FnMut(&A) -> Result<B>) -> Result<Expr<B>> {
        Ok(match self {
            Self::True => Expr::True,
            Self::False => Expr::False,
            Self::Atom(a) => Expr::Atom(f(a)?),
            Self::All(v) => Expr::All(v.iter().map(|a| a.compile(f)).collect::<Result<_>>()?),
            Self::Any(v) => Expr::Any(v.iter().map(|a| a.compile(f)).collect::<Result<_>>()?),
            Self::Not(a) => Expr::Not(Box::new(a.compile(f)?)),
        })
    }
    fn evaluate(&self, f: &mut impl FnMut(&A) -> Result<Truth>) -> Result<Truth> {
        Ok(match self {
            Self::True => Truth::Yes,
            Self::False => Truth::No,
            Self::Atom(a) => f(a)?,
            Self::Not(a) => a.evaluate(f)?.negate(),
            Self::All(v) => {
                let mut unknown = false;
                for a in v {
                    match a.evaluate(f)? {
                        Truth::No => return Ok(Truth::No),
                        Truth::Unknown => unknown = true,
                        Truth::Yes => {}
                    }
                }
                if unknown { Truth::Unknown } else { Truth::Yes }
            }
            Self::Any(v) => {
                let mut unknown = false;
                for a in v {
                    match a.evaluate(f)? {
                        Truth::Yes => return Ok(Truth::Yes),
                        Truth::Unknown => unknown = true,
                        Truth::No => {}
                    }
                }
                if unknown { Truth::Unknown } else { Truth::No }
            }
        })
    }
}

/// Missing, native undecodable, and backend unsupported are not equivalent.
/// A backend must preflight unsupported fields; a decode error is reported
/// when a needed field is read, never converted to Missing or false.
pub use crate::metadata::{
    CountUnit, EcoExtension, EcoScheme, Fact, Field, MetadataView, NumberField, PlayerSide,
    RatingCategory, RatingKind, RatingSystem, ReportedCount, TextField,
};
pub use crate::metadata::{Score, TimeControls};
/// A relation of the two known ratings. Mean comparisons are exact,
/// including half points, without rounding or integer division.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RatingRelation {
    Mean,
    WhiteMinusBlack,
    AbsoluteDifference,
}
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum MetadataAtom {
    Text {
        field: TextField,
        mode: TextMatch,
        value: String,
    },
    Number {
        field: NumberField,
        min: Option<u32>,
        max: Option<u32>,
    },
    Date(DateRange),
    EventDate(DateRange),
    Rating {
        side: PlayerSide,
        kind: RatingKind,
        min: Option<u32>,
        max: Option<u32>,
    },
    ReportedCount {
        unit: CountUnit,
        min: Option<u32>,
        max: Option<u32>,
    },
    RatingPair {
        relation: RatingRelation,
        range: Range,
    },
    EcoRange(EcoRange),
    Score(Score),
    TimeControl(TimeControl),
    Missing(Field),
    Present(Field),
}
impl MetadataAtom {
    /// All required source facts, without allocation. Pair predicates
    /// require both ratings even if a Boolean branch cannot be reached.
    pub fn fields(&self) -> impl Iterator<Item = Field> {
        let single = |f| [Some(f), None];
        match self {
            Self::Text { field, .. } => single(Field::Text(*field)),
            Self::Number { field, .. } => single(Field::Number(*field)),
            Self::Date(_) => single(Field::Date),
            Self::EventDate(_) => single(Field::EventDate),
            Self::Rating { side, kind, .. } => single(Field::Rating(*side, *kind)),
            Self::ReportedCount { unit, .. } => single(Field::ReportedCount(*unit)),
            Self::RatingPair { .. } => [
                Some(Field::Number(NumberField::WhiteElo)),
                Some(Field::Number(NumberField::BlackElo)),
            ],
            Self::EcoRange(_) => single(Field::EcoCode),
            Self::Score(_) => single(Field::Score),
            Self::TimeControl(_) => single(Field::TimeControl),
            Self::Missing(f) | Self::Present(f) => single(*f),
        }
        .into_iter()
        .flatten()
    }
    fn validate(&self) -> Result<()> {
        match self {
            Self::Text { mode, value, .. }
                if value.len() > 16384 || Needle::new(value, *mode).is_none() =>
            {
                Err(QueryError::Invalid("blank or oversized text predicate"))
            }
            Self::Number { min, max, .. }
            | Self::Rating { min, max, .. }
            | Self::ReportedCount { min, max, .. }
                if min.is_none() && max.is_none() || min.zip(*max).is_some_and(|(a, b)| a > b) =>
            {
                Err(QueryError::Invalid("invalid numeric bounds"))
            }
            Self::RatingPair { relation, range }
                if (range.from.is_none() && range.to.is_none())
                    || range.from.zip(range.to).is_some_and(|(a, b)| a > b)
                    || (*relation != RatingRelation::WhiteMinusBlack
                        && [range.from, range.to].into_iter().flatten().any(|v| v < 0)) =>
            {
                Err(QueryError::Invalid("rating relation bounds"))
            }
            Self::EcoRange(r)
                if !eco_valid(r.from)
                    || !eco_valid(r.to)
                    || eco_scheme(*r).is_err()
                    || eco_bounds(*r).0 > eco_bounds(*r).1 =>
            {
                Err(QueryError::Invalid("ECO range"))
            }
            Self::Score(Score::Unknown) => Err(QueryError::Invalid(
                "unknown score: use missing score predicate",
            )),
            Self::Date(r) | Self::EventDate(r) if r.from.is_none() && r.to.is_none() => {
                Err(QueryError::Invalid("empty date range"))
            }
            Self::Date(r) | Self::EventDate(r)
                if [r.from, r.to].into_iter().flatten().any(|d| !d.valid())
                    || r.from
                        .zip(r.to)
                        .is_some_and(|(a, b)| date_interval(a).0 > date_interval(b).1) =>
            {
                Err(QueryError::Invalid("invalid or reversed date range"))
            }
            _ => Ok(()),
        }
    }
}
/// Inclusive real-calendar interval for a valid partial date.
fn date_interval(d: PartialDate) -> (i32, i32) {
    let month = d.month.unwrap_or(12);
    let last = match month {
        2 if d.year.is_multiple_of(4)
            && (!d.year.is_multiple_of(100) || d.year.is_multiple_of(400)) =>
        {
            29
        }
        2 => 28,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    };
    (
        crate::metadata::date_key(d.year, d.month.unwrap_or(1), d.day.unwrap_or(1)),
        crate::metadata::date_key(d.year, month, d.day.unwrap_or(last)),
    )
}
/// Validate a decoded date. Entirely absent dates stay absent; contradictory
/// components are undecodable. Native import adapters normalize the same way.
pub fn date_fact(year: Option<u16>, month: Option<u8>, day: Option<u8>) -> Fact<PartialDate> {
    match year {
        None if month.is_none() && day.is_none() => Fact::Missing,
        None => Fact::Undecodable,
        Some(year) => {
            let d = PartialDate { year, month, day };
            if d.valid() {
                Fact::Value(d)
            } else {
                Fact::Undecodable
            }
        }
    }
}
fn date_matches(value: PartialDate, range: DateRange) -> Result<Truth> {
    if !value.valid() {
        return Err(QueryError::Undecodable("date"));
    }
    let (lo, hi) = date_interval(value);
    let from = range.from.map_or(i32::MIN, |d| date_interval(d).0);
    let to = range.to.map_or(i32::MAX, |d| date_interval(d).1);
    // Partial overlap is uncertain, including under NOT.
    Ok(if lo >= from && hi <= to {
        Truth::Yes
    } else if hi < from || lo > to {
        Truth::No
    } else {
        Truth::Unknown
    })
}
fn eco_valid(c: EcoCode) -> bool {
    c.code <= 499 && c.extension.is_none_or(EcoExtension::valid)
}
fn eco_scheme(r: EcoRange) -> Result<Option<EcoScheme>> {
    let a = r.from.extension.map(|e| e.scheme);
    let b = r.to.extension.map(|e| e.scheme);
    if a.zip(b).is_some_and(|(a, b)| a != b) {
        return Err(QueryError::Invalid("mixed ECO schemes"));
    }
    Ok(a.or(b))
}
fn eco_bounds(r: EcoRange) -> (u32, u32) {
    // 256 leaves per base code, independent of native wire encoding.
    let key = |c: EcoCode, upper: bool| {
        u32::from(c.code) * 256
            + c.extension.map_or(if upper { 255 } else { 0 }, |e| {
                u32::from(e.subdivision) + 1
            })
    };
    (key(r.from, false), key(r.to, true))
}
fn eco_matches(code: EcoCode, range: EcoRange) -> Result<Truth> {
    if !eco_valid(code) {
        return Err(QueryError::Undecodable("ECO"));
    }
    let (from, to) = eco_bounds(range);
    let base = u32::from(code.code) * 256;
    if base + 255 < from || base > to {
        return Ok(Truth::No);
    }
    if base >= from && base + 255 <= to {
        return Ok(Truth::Yes);
    }
    let Some(e) = code.extension else {
        return Ok(Truth::Unknown);
    };
    if eco_scheme(range)? != Some(e.scheme) {
        return Ok(Truth::Unknown);
    }
    let key = base + u32::from(e.subdivision) + 1;
    Ok(Truth::known(from <= key && key <= to))
}
fn rating_pair(view: &impl MetadataView, relation: RatingRelation, range: Range) -> Result<Truth> {
    fn read(r: Fact<u32>) -> Result<Option<i64>> {
        match r {
            Fact::Value(v) if v > 0 => Ok(Some(i64::from(v))),
            Fact::Missing | Fact::Value(_) => Ok(None),
            Fact::Undecodable => Err(QueryError::Undecodable("rating")),
            Fact::Unsupported => Err(QueryError::Unsupported("rating")),
        }
    }
    let w = read(view.number(NumberField::WhiteElo))?;
    let b = read(view.number(NumberField::BlackElo))?;
    let (Some(w), Some(b)) = (w, b) else {
        return Ok(Truth::Unknown);
    };
    let (value, scale) = match relation {
        RatingRelation::Mean => (w + b, 2),
        RatingRelation::WhiteMinusBlack => (w - b, 1),
        RatingRelation::AbsoluteDifference => ((w - b).abs(), 1),
    };
    Ok(Truth::known(
        range.from.is_none_or(|n| value >= i64::from(n) * scale)
            && range.to.is_none_or(|n| value <= i64::from(n) * scale),
    ))
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum RecordKind {
    Game,
    Analysis,
    GuidingText,
    // Preserve native serialized record discriminants.
    NonPlayable,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub enum Eligibility {
    #[default]
    Games,
    Analysis,
    GamesAndAnalysis,
    GuidingTexts,
}
impl Eligibility {
    pub fn accepts(self, kind: RecordKind) -> bool {
        matches!(
            (self, kind),
            (Self::Games | Self::GamesAndAnalysis, RecordKind::Game)
                | (
                    Self::Analysis | Self::GamesAndAnalysis,
                    RecordKind::Analysis
                )
                | (Self::GuidingTexts, RecordKind::GuidingText)
        )
    }
}
#[derive(Clone, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub struct FragmentCondition {
    pub look_for: Fragment,
    pub alternatives: Fragment,
    pub exclude: Fragment,
    pub mirror_horizontal: bool,
    pub mirror_vertical: bool,
}
impl FragmentCondition {
    pub fn new(look_for: Fragment) -> Self {
        Self {
            look_for,
            ..Self::default()
        }
    }
    pub fn validate(&self) -> Result<()> {
        let boards = [&self.look_for, &self.alternatives, &self.exclude];
        if boards.iter().all(|b| b.is_empty()) {
            return Err(QueryError::Invalid("empty fragment"));
        }
        if boards.iter().any(|b| b.men.iter().any(|&(sq, _)| sq > 63)) {
            return Err(QueryError::Invalid("fragment square outside board"));
        }
        let mut seen = 0u64;
        for &(sq, _) in &self.look_for.men {
            let bit = 1u64 << sq;
            if seen & bit != 0 {
                return Err(QueryError::Invalid("multiple required men on one square"));
            }
            seen |= bit;
        }
        Ok(())
    }
}
/// Only existing, qualified pure role-count/exact-pawn primitives here.
/// Exact chess-position identity, independent of halfmove/fullmove
/// clocks, hashing and Board96 transport bytes. Active castling rights
/// retain their rook squares (including Chess960). En passant is part of
/// identity only if a legal pawn capture is available, matching the
/// existing native PlyByte exact-key contract.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExactPosition {
    pieces: [u64; 12],
    black: bool,
    chess960: bool,
    rights: u8,
    rooks: [u8; 4],
    ep: u8,
}
impl ExactPosition {
    /// The caller supplies a valid GigaChess board with live check caches.
    pub fn from_board(b: &Board) -> Self {
        let mut pieces = [0; 12];
        for (c, color) in [Color::White, Color::Black].into_iter().enumerate() {
            for (r, role) in [
                Role::Pawn,
                Role::Knight,
                Role::Bishop,
                Role::Rook,
                Role::Queen,
                Role::King,
            ]
            .into_iter()
            .enumerate()
            {
                pieces[c * 6 + r] = b.piece_bb(color, role);
            }
        }
        let rights = b.castling_rights();
        let mut rooks = [64; 4];
        for (i, rook) in rooks.iter_mut().enumerate() {
            if rights & (1 << i) != 0 {
                *rook = b.castling_rook_square(i as u8).0;
            }
        }
        Self {
            pieces,
            black: b.turn() == Color::Black,
            chess960: b.is_chess960(),
            rights,
            rooks,
            ep: Self::legal_ep(b),
        }
    }
    fn legal_ep(b: &Board) -> u8 {
        b.en_passant()
            .filter(|&sq| {
                b.legal_moves().iter().any(|m| {
                    m.to() == sq && b.piece_at(m.from()).is_some_and(|p| p.role == Role::Pawn)
                })
            })
            .map_or(64, |s| s.0)
    }
    /// Reversible exact identity, no hash collision and no heap allocation.
    /// Layout matches the existing logical 104-byte native exact key;
    /// this is not a new storage-format promise.
    pub fn key(&self) -> [u8; 104] {
        let mut key = [0; 104];
        for (i, p) in self.pieces.iter().enumerate() {
            key[i * 8..i * 8 + 8].copy_from_slice(&p.to_le_bytes());
        }
        key[96..100].copy_from_slice(&[
            u8::from(self.black),
            u8::from(self.chess960),
            self.rights,
            self.ep,
        ]);
        key[100..104].copy_from_slice(&self.rooks);
        key
    }
    /// Compare exact identity on a board whose check caches are current.
    pub fn holds(&self, b: &Board) -> bool {
        if self.black != (b.turn() == Color::Black)
            || self.chess960 != b.is_chess960()
            || self.rights != b.castling_rights()
        {
            return false;
        }
        for (c, color) in [Color::White, Color::Black].into_iter().enumerate() {
            for (r, role) in [
                Role::Pawn,
                Role::Knight,
                Role::Bishop,
                Role::Rook,
                Role::Queen,
                Role::King,
            ]
            .into_iter()
            .enumerate()
            {
                if self.pieces[c * 6 + r] != b.piece_bb(color, role) {
                    return false;
                }
            }
        }
        for (i, &rook) in self.rooks.iter().enumerate() {
            if self.rights & (1 << i) != 0 && rook != b.castling_rook_square(i as u8).0 {
                return false;
            }
        }
        self.ep == Self::legal_ep(b)
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum BoardAtom {
    Exact(ExactPosition),
    Material(MaterialCondition),
    Fragment(FragmentCondition),
    RoleCount {
        color: Color,
        role: Role,
        min: u8,
        max: u8,
    },
    PawnMask {
        color: Color,
        mask: u64,
    },
}
impl BoardAtom {
    fn validate(&self) -> Result<()> {
        match self {
            Self::Fragment(f) => f.validate(),
            Self::Material(m) => m.validate(),
            Self::RoleCount { min, max, .. } if min > max || *max > 64 => {
                Err(QueryError::Invalid("role count bounds"))
            }
            _ => Ok(()),
        }
    }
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
        let pawn = b.piece_bb(b.turn(), Role::Pawn) & (1u64 << m.from().0) != 0;
        if m.promotion().is_some()
            || b.occ_color(b.turn().other()) & (1u64 << m.to().0) != 0
            || (pawn && m.from().0 % 8 != m.to().0 % 8)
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum VariationScope {
    Mainline,
    AllVariations,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Window {
    first: u16,
    last: u16,
    length: u16,
    numbering: MoveNumbering,
    scope: VariationScope,
}
impl Window {
    pub fn new(
        first: u16,
        last: u16,
        length: u16,
        numbering: MoveNumbering,
        scope: VariationScope,
    ) -> Result<Self> {
        if first == 0 || first > last || length == 0 {
            return Err(QueryError::Invalid("invalid move window"));
        }
        Ok(Self {
            first,
            last,
            length,
            numbering,
            scope,
        })
    }
    pub fn first(self) -> u16 {
        self.first
    }
    pub fn last(self) -> u16 {
        self.last
    }
    pub fn length(self) -> u16 {
        self.length
    }
    pub fn numbering(self) -> MoveNumbering {
        self.numbering
    }
    pub fn scope(self) -> VariationScope {
        self.scope
    }
}
/// Copy the state at a variation's parent position and restore that state
/// on branch entry. Never carry a run from a sibling. Backends supply the
/// counted move label (initial position or move just played).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Persistence {
    run: u16,
    last_ply: Option<u32>,
    start: u32,
}
impl Persistence {
    pub fn observe(
        &mut self,
        window: Window,
        ply: u32,
        move_number: u32,
        matched: bool,
    ) -> Option<u32> {
        if self.last_ply.and_then(|n| n.checked_add(1)) != Some(ply) {
            self.run = 0;
        }
        self.last_ply = Some(ply);
        let matched =
            matched && (u32::from(window.first)..=u32::from(window.last)).contains(&move_number);
        if matched && self.run == 0 {
            self.start = ply;
        }
        self.run = matcher::persistence(self.run, matched);
        (self.run >= window.length).then_some(self.start)
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PositionSearch {
    pub expression: Expr<BoardAtom>,
    pub window: Window,
}
impl PositionSearch {
    pub fn new(expression: Expr<BoardAtom>, window: Window) -> Result<Self> {
        expression.validate(BoardAtom::validate)?;
        Ok(Self { expression, window })
    }
}
/// Exists(A) AND Exists(B) is independent record-level existence.
/// Exists(A AND B) tests a simultaneous board and one persistence run.
/// NOT Exists(A) means no qualifying witness, not Exists(NOT A).
#[derive(Clone, Debug, PartialEq, Eq)]
#[non_exhaustive]
pub enum RecordAtom {
    Annotation(crate::annotation::Predicate),
    Metadata(MetadataAtom),
    Exists(PositionSearch),
    Terminal(crate::metadata::Ending),
    Extension(crate::extension::Predicate),
}
/// Witnesses are attributed to a compiled existential clause; no arbitrary
/// board is returned for a record-level Boolean expression. Absence and
/// negative existential conclusions have no positive occurrence.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct WitnessRef<'a> {
    pub clause: u32,
    pub endpoint: OccurrenceRef<'a>,
    pub start_ply: u32,
}
impl WitnessRef<'_> {
    pub fn well_formed(&self) -> bool {
        self.endpoint.well_formed() && self.start_ply <= self.endpoint.ply
    }
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Projection {
    #[default]
    Ids,
    FirstWitnessPerClause,
    AllWitnesses,
}
/// Maximum charged storage for one record's explicitly requested witnesses.
/// This is an in-memory allocation budget, not a wire-format byte count.
pub const MAX_WITNESS_BYTES: usize = 16 * 1024 * 1024;

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
#[non_exhaustive]
pub enum Sort {
    #[default]
    Id,
    YearAscending,
    YearDescending,
    WhiteEloDescending,
    BlackEloDescending,
    StrongestDescending,
    DateAscending,
    DateDescending,
}
impl Sort {
    fn fields(self) -> &'static [Field] {
        use NumberField as N;
        match self {
            Self::Id => &[],
            Self::YearAscending | Self::YearDescending => &[Field::Number(N::Year)],
            Self::WhiteEloDescending => &[Field::Number(N::WhiteElo)],
            Self::BlackEloDescending => &[Field::Number(N::BlackElo)],
            Self::StrongestDescending => &[Field::Number(N::WhiteElo), Field::Number(N::BlackElo)],
            Self::DateAscending | Self::DateDescending => &[Field::Date],
        }
    }
    /// Missing values last in either direction. Strongest uses twice the
    /// exact average of available positive ratings, then strongest player.
    /// Partial dates compare known components, absent month/day as zero.
    pub fn key(self, id: GameId, view: &impl MetadataView) -> Result<SortKey> {
        fn optional<T>(f: Fact<T>) -> Result<Option<T>> {
            match f {
                Fact::Value(n) => Ok(Some(n)),
                Fact::Missing => Ok(None),
                Fact::Undecodable => Err(QueryError::Undecodable("sort field")),
                Fact::Unsupported => Err(QueryError::Unsupported("sort field")),
            }
        }
        let rating =
            |f| Ok::<_, QueryError>(optional(view.number(f))?.filter(|n| *n > 0).map(u64::from));
        let (value, tie) = match self {
            Self::Id => (Some(0), 0),
            Self::YearAscending | Self::YearDescending => {
                (optional(view.number(NumberField::Year))?.map(u64::from), 0)
            }
            Self::WhiteEloDescending => (rating(NumberField::WhiteElo)?, 0),
            Self::BlackEloDescending => (rating(NumberField::BlackElo)?, 0),
            Self::StrongestDescending => {
                let w = rating(NumberField::WhiteElo)?;
                let b = rating(NumberField::BlackElo)?;
                (
                    match (w, b) {
                        (Some(w), Some(b)) => Some(w + b),
                        (Some(n), None) | (None, Some(n)) => Some(n * 2),
                        (None, None) => None,
                    },
                    w.max(b).unwrap_or(0),
                )
            }
            Self::DateAscending | Self::DateDescending => {
                let date = optional(view.date())?;
                if date.is_some_and(|d| !d.valid()) {
                    return Err(QueryError::Undecodable("sort date"));
                }
                (
                    date.map(|d| {
                        crate::metadata::date_key(d.year, d.month.unwrap_or(0), d.day.unwrap_or(0))
                            as u64
                    }),
                    0,
                )
            }
        };
        let descending = matches!(
            self,
            Self::YearDescending
                | Self::WhiteEloDescending
                | Self::BlackEloDescending
                | Self::StrongestDescending
                | Self::DateDescending
        );
        Ok(SortKey {
            missing: value.is_none(),
            value: value.map_or(0, |n| if descending { u64::MAX - n } else { n }),
            tie: if descending { u64::MAX - tie } else { tie },
            id,
        })
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Query {
    expression: Expr<RecordAtom>,
    eligibility: Eligibility,
    sort: Sort,
    projection: Projection,
    annotation_inventory: Option<crate::annotation::Inventory>,
    state: crate::lifecycle::StateSelection,
}
impl Query {
    pub fn new(expression: Expr<RecordAtom>) -> Self {
        Self {
            expression,
            eligibility: Eligibility::Games,
            sort: Sort::Id,
            projection: Projection::Ids,
            annotation_inventory: None,
            state: crate::lifecycle::StateSelection::Active,
        }
    }
    pub fn with_state(mut self, state: crate::lifecycle::StateSelection) -> Self {
        self.state = state;
        self
    }
    pub fn state(&self) -> crate::lifecycle::StateSelection {
        self.state
    }
    /// Require the exact source inventory, refusing a narrower projection.
    /// With no requirement, annotation atoms search the reader's advertised inventory.
    pub fn with_annotation_inventory(mut self, inventory: crate::annotation::Inventory) -> Self {
        self.annotation_inventory = Some(inventory);
        self
    }
    pub fn required_annotation_inventory(&self) -> Option<crate::annotation::Inventory> {
        self.annotation_inventory
    }
    pub fn with_eligibility(mut self, v: Eligibility) -> Self {
        self.eligibility = v;
        self
    }
    pub fn with_sort(mut self, v: Sort) -> Self {
        self.sort = v;
        self
    }
    pub fn with_projection(mut self, v: Projection) -> Self {
        self.projection = v;
        self
    }
    pub fn eligibility(&self) -> Eligibility {
        self.eligibility
    }
    pub fn sort(&self) -> Sort {
        self.sort
    }
    pub fn projection(&self) -> Projection {
        self.projection
    }
    pub fn expression(&self) -> &Expr<RecordAtom> {
        &self.expression
    }
    /// Inspect referenced fields after validation, allowing adapters to
    /// load optional native attributes only when needed.
    pub fn references(&self, field: Field) -> bool {
        fn has(e: &Expr<RecordAtom>, field: Field) -> bool {
            match e {
                Expr::Atom(RecordAtom::Metadata(m)) => m.fields().any(|f| f == field),
                Expr::All(v) | Expr::Any(v) => v.iter().any(|e| has(e, field)),
                Expr::Not(e) => has(e, field),
                _ => false,
            }
        }
        has(&self.expression, field)
    }
    pub fn references_annotations(&self) -> bool {
        fn has(e: &Expr<RecordAtom>) -> bool {
            match e {
                Expr::Atom(RecordAtom::Annotation(_)) => true,
                Expr::All(v) | Expr::Any(v) => v.iter().any(has),
                Expr::Not(x) => has(x),
                _ => false,
            }
        }
        has(&self.expression)
    }
    pub fn validate(&self) -> Result<()> {
        // Bound expression depth before traversing it for the inventory check.
        self.expression.validate(|a| match a {
            RecordAtom::Annotation(a) => a.validate(),
            RecordAtom::Metadata(m) => m.validate(),
            RecordAtom::Exists(p) => p.expression.validate(BoardAtom::validate),
            RecordAtom::Terminal(_) => Ok(()),
            RecordAtom::Extension(p) => p.validate(),
        })?;
        if self.annotation_inventory.is_some_and(|inventory| {
            inventory == crate::annotation::Inventory::Unspecified || !self.references_annotations()
        }) {
            return Err(QueryError::Invalid("annotation inventory requirement"));
        }
        Ok(())
    }
}

/// Semantic support is separate from acceleration and ownership. Backends
/// implement this check before accessing records, including empty databases.
pub trait Capabilities {
    /// Inventory actually searched by supported annotation predicates.
    fn annotation_inventory(&self) -> crate::annotation::Inventory {
        crate::annotation::Inventory::Unspecified
    }
    /// Check both predicate semantics and the required source inventory.
    /// Logical storage is not a proof about the original native source.
    fn supports_annotation_inventory(
        &self,
        predicate: &crate::annotation::Predicate,
        inventory: crate::annotation::Inventory,
    ) -> bool {
        inventory != crate::annotation::Inventory::Unspecified
            && self.annotation_inventory() == inventory
            && self.annotation(predicate)
    }
    /// False until the backend qualifies this precise annotation predicate/scope.
    fn annotation(&self, _predicate: &crate::annotation::Predicate) -> bool {
        false
    }
    fn field(&self, field: Field) -> bool;
    fn eco_scheme(&self, _scheme: EcoScheme) -> bool {
        false
    }
    fn eligibility(&self, scope: Eligibility) -> bool;
    /// Existing active-only drivers never silently include deleted records.
    fn state(&self, state: crate::lifecycle::StateSelection) -> bool {
        state == crate::lifecycle::StateSelection::Active
    }
    fn sort(&self, sort: Sort) -> bool;
    /// No implicit support for new temporal or board semantics.
    fn variation_scope(&self, _scope: VariationScope) -> bool {
        false
    }
    fn board_atom(&self, _atom: &BoardAtom) -> bool {
        false
    }
    /// Validate the exact version, schema and canonical parameters, not just a name.
    fn extension_predicate(&self, _predicate: &crate::extension::Predicate) -> bool {
        false
    }
    fn record_atom(&self, _atom: &RecordAtom) -> bool {
        false
    }
    fn projection(&self, _projection: Projection) -> bool {
        false
    }
}
/// Validate every requested capability, even an unreachable Boolean leaf.
pub fn validate_capabilities(query: &Query, caps: &impl Capabilities) -> Result<()> {
    query.validate()?;
    if query
        .required_annotation_inventory()
        .is_some_and(|i| i != caps.annotation_inventory())
    {
        return Err(QueryError::Unsupported("required annotation inventory"));
    }
    if !caps.state(query.state)
        || !caps.eligibility(query.eligibility)
        || !caps.sort(query.sort)
        || !caps.projection(query.projection)
        || query.sort.fields().iter().any(|f| !caps.field(*f))
    {
        return Err(QueryError::Unsupported("query scope/sort/projection"));
    }
    query.expression.validate(|atom| {
        if !caps.record_atom(atom) {
            return Err(QueryError::Unsupported("record predicate"));
        }
        match atom {
            RecordAtom::Metadata(MetadataAtom::EcoRange(r))
                if eco_scheme(*r)?.is_some_and(|s| !caps.eco_scheme(s)) =>
            {
                Err(QueryError::Unsupported("ECO extension scheme"))
            }
            RecordAtom::Metadata(m) if !m.fields().all(|f| caps.field(f)) => {
                Err(QueryError::Unsupported("metadata field"))
            }
            RecordAtom::Extension(p) if !caps.extension_predicate(p) => {
                Err(QueryError::Unsupported("extension predicate"))
            }
            RecordAtom::Annotation(p) if !caps.annotation(p) => {
                Err(QueryError::Unsupported("annotation predicate/scope"))
            }
            RecordAtom::Exists(p) => {
                if !caps.variation_scope(p.window.scope()) {
                    return Err(QueryError::Unsupported("variation execution"));
                }
                p.expression.validate(|b| {
                    if caps.board_atom(b) {
                        Ok(())
                    } else {
                        Err(QueryError::Unsupported("board predicate"))
                    }
                })
            }
            _ => Ok(()),
        }
    })
}
/// Optional query membership and ranked page execution. A driver does not
/// need to implement witness retrieval. Cancellation composes the per-call
/// token with the enclosing read scope.
pub trait QueryPages: crate::read::ReadSession {
    fn capabilities(&self) -> impl Capabilities + '_;
    fn page(
        &self,
        query: &Query,
        request: &PageRequest,
        cancel: Cancellation<'_>,
    ) -> std::result::Result<Page, Self::Error>;
}
/// Independently optional single-record evidence collection.
pub trait QueryWitnesses: crate::read::ReadSession {
    fn witness_capabilities(&self) -> impl Capabilities + '_;
    fn record_witnesses(
        &self,
        id: GameId,
        query: &Query,
        cancel: Cancellation<'_>,
    ) -> std::result::Result<Option<Vec<Witness>>, Self::Error>;
}
/// Convenience bound for a full query session, not another implementation.
pub trait QuerySession: QueryPages + QueryWitnesses {}
impl<T: QueryPages + QueryWitnesses> QuerySession for T {}

#[derive(Clone, Debug)]
enum MetadataOp {
    Text(TextField, Needle),
    Number(NumberField, Option<u32>, Option<u32>),
    Date(DateRange),
    EventDate(DateRange),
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
            MetadataAtom::Date(r) => Self::Date(*r),
            MetadataAtom::EventDate(r) => Self::EventDate(*r),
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
            Self::Date(r) | Self::EventDate(r) => match if matches!(self, Self::Date(_)) {
                view.date()
            } else {
                view.event_date()
            } {
                Fact::Value(d) => date_matches(d, *r),
                Fact::Missing => Ok(Truth::Unknown),
                Fact::Undecodable => Err(QueryError::Undecodable("date")),
                Fact::Unsupported => Err(QueryError::Unsupported("date")),
            },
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
        let label = self.labels.at(ply, self.window.numbering);
        if label > u32::from(self.window.last) {
            self.done = true;
            return;
        }
        let matched = label >= u32::from(self.window.first)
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

/// Shared endpoint move labels derived from the record start, not from
/// mutable post-move board caches. Null moves consume a ply normally.
#[derive(Clone, Copy, Debug)]
pub struct MoveLabels {
    first: u32,
    black: bool,
}
impl MoveLabels {
    pub fn new(start: &Board) -> Self {
        Self {
            first: u32::from(start.fullmove_number()),
            black: start.turn() == Color::Black,
        }
    }
    pub fn at(self, ply: u32, numbering: MoveNumbering) -> u32 {
        let first = if numbering == MoveNumbering::Relative {
            1
        } else {
            self.first
        };
        first
            + if ply == 0 {
                0
            } else {
                (ply - 1 + u32::from(self.black)) / 2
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
/// Owned result evidence is allocated only for requested witness projections.
/// The endpoint path is the native branch path, not an arbitrary board
/// selected after a record matches.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Witness {
    pub clause: u32,
    pub game: GameId,
    pub variation: Vec<u32>,
    pub ply: u32,
    pub next: Option<u16>,
    pub start_ply: u32,
}
impl Witness {
    pub fn borrowed(&self) -> WitnessRef<'_> {
        WitnessRef {
            clause: self.clause,
            endpoint: OccurrenceRef {
                game: self.game,
                variation: &self.variation,
                ply: self.ply,
                next: self.next,
            },
            start_ply: self.start_ply,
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

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct Snapshot {
    pub source: [u8; 16],
    pub generation: u64,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct SortKey {
    missing: bool,
    value: u64,
    tie: u64,
    id: GameId,
}
impl SortKey {
    pub fn id(self) -> GameId {
        self.id
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Cursor {
    snapshot: Snapshot,
    query: Query,
    opening: Option<ExactPosition>,
    after: SortKey,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PageRequest {
    limit: usize,
    after: Option<Cursor>,
    exact_total: bool,
}
impl PageRequest {
    pub fn new(limit: usize) -> Result<Self> {
        if !(1..=1000).contains(&limit) {
            return Err(QueryError::Invalid("page size 1..1000"));
        }
        Ok(Self {
            limit,
            after: None,
            exact_total: false,
        })
    }
    /// Exact membership count only: no ranked IDs, cursor or witnesses.
    /// The caller may normalize sort to Id because counting is independent of ranking.
    pub fn count_only() -> Self {
        Self {
            limit: 0,
            after: None,
            exact_total: true,
        }
    }
    pub fn after(mut self, cursor: Cursor) -> Self {
        self.after = Some(cursor);
        self
    }
    /// Number of ranked rows requested; zero denotes a count-only operation.
    pub fn limit(&self) -> usize {
        self.limit
    }
    pub fn is_count_only(&self) -> bool {
        self.limit == 0
    }
    /// Validate the complete binding before a native ordered scan. The returned
    /// canonical key is an exclusive lower bound, including the ID tie-breaker.
    /// Exact totals still describe the whole selection, not the suffix.
    pub fn validated_boundary(
        &self,
        snapshot: Snapshot,
        query: &Query,
        opening: Option<&ExactPosition>,
    ) -> Result<Option<SortKey>> {
        query.validate()?;
        if self.is_count_only() && self.after.is_some() {
            return Err(QueryError::Invalid(
                "count-only request cannot resume a cursor",
            ));
        }
        if let Some(c) = &self.after {
            if c.snapshot != snapshot {
                return Err(QueryError::StaleCursor);
            }
            if c.query != *query || c.opening.as_ref() != opening {
                return Err(QueryError::CursorQueryMismatch);
            }
            Ok(Some(c.after))
        } else {
            Ok(None)
        }
    }
    /// Finish an independently executed, already ordered native page.
    /// The driver must prove exact membership, order and whether more rows exist.
    /// No generic top-N collection or rescan is required.
    pub fn finish_ordered(
        &self,
        snapshot: Snapshot,
        query: &Query,
        opening: Option<&ExactPosition>,
        keys: &[SortKey],
        more: bool,
        exact_total: Option<u64>,
    ) -> Result<Page> {
        let boundary = self.validated_boundary(snapshot, query, opening)?;
        if keys.len() > self.limit
            || (more && (keys.is_empty() || keys.len() != self.limit))
            || exact_total.is_some() != self.exact_total
            || exact_total
                .is_some_and(|n| n < keys.len() as u64 || (more && n <= keys.len() as u64))
            || keys.windows(2).any(|pair| pair[0] >= pair[1])
            || keys.iter().any(|k| {
                (k.missing && k.value != 0)
                    || (query.sort == Sort::Id && (k.missing || k.value != 0 || k.tie != 0))
            })
            || keys
                .first()
                .is_some_and(|k| boundary.is_some_and(|b| *k <= b))
        {
            return Err(QueryError::Invalid("native ordered page"));
        }
        let next = if more {
            Some(Cursor {
                snapshot,
                query: query.clone(),
                opening: opening.cloned(),
                after: *keys.last().expect("validated nonempty"),
            })
        } else {
            None
        };
        Ok(Page {
            ids: keys.iter().map(|k| k.id).collect(),
            next,
            exact_total,
        })
    }
    /// Whether the request requires an exact complete membership count.
    pub fn wants_total(&self) -> bool {
        self.exact_total
    }
    pub fn with_total(mut self) -> Self {
        self.exact_total = true;
        self
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Page {
    pub ids: Vec<GameId>,
    pub next: Option<Cursor>,
    pub exact_total: Option<u64>,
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
    snapshot: Snapshot,
    query: &'a Query,
    opening: Option<&'a ExactPosition>,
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
        let after = request.validated_boundary(snapshot, query, opening)?;
        Ok(Self {
            snapshot,
            query,
            opening,
            sort: query.sort,
            limit: request.limit,
            after,
            exact_total: request.exact_total,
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
            self.after.map(|k| k.id)
        } else {
            None
        }
    }
    pub fn ordered_id_complete(&self) -> bool {
        self.sort == Sort::Id && !self.exact_total && self.rows.len() > self.limit
    }
    pub fn finish(mut self) -> (Page, Vec<T>) {
        let more = self.rows.len() > self.limit;
        if more {
            self.rows.pop_last();
        }
        let next = if more {
            self.rows.last_key_value().map(|(k, _)| Cursor {
                snapshot: self.snapshot,
                query: self.query.clone(),
                opening: self.opening.cloned(),
                after: *k,
            })
        } else {
            None
        };
        let (ids, payloads) = self.rows.into_iter().map(|(k, v)| (k.id, v)).unzip();
        (
            Page {
                ids,
                next,
                exact_total: self.exact_total.then_some(self.total),
            },
            payloads,
        )
    }
}

/// ID-only facade over the shared ranked selection. Count-only requests
/// have their own accumulator and never enter the ranking machinery.
pub struct PageCollector<'a>(PageExecution<'a>);
enum PageExecution<'a> {
    Count(u64),
    Ranked(RankedPage<'a, ()>),
}
impl<'a> PageCollector<'a> {
    pub fn new(snapshot: Snapshot, query: &'a Query, request: &'a PageRequest) -> Result<Self> {
        if request.is_count_only() {
            request.validated_boundary(snapshot, query, None)?;
            Ok(Self(PageExecution::Count(0)))
        } else {
            Ok(Self(PageExecution::Ranked(RankedPage::new(
                snapshot, query, request, None,
            )?)))
        }
    }
    #[inline(always)]
    pub fn push(&mut self, id: GameId, view: &impl MetadataView) -> Result<()> {
        match &mut self.0 {
            PageExecution::Count(total) => add(total, 1),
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
    pub fn finish(self) -> Page {
        match self.0 {
            PageExecution::Count(total) => Page {
                ids: Vec::new(),
                next: None,
                exact_total: Some(total),
            },
            PageExecution::Ranked(page) => page.finish().0,
        }
    }
}
/// Exact statistics for one continuation bucket. Each eligible record
/// contributes once at its first mainline occurrence. None is the terminal
/// continuation, not a null move; null moves retain their moves2 word.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ExplorerStats {
    pub count: u64,
    pub white_wins: u64,
    pub black_wins: u64,
    pub draws: u64,
    pub both_lost: u64,
    pub unfinished: u64,
    pub unscored: u64,
    pub rating_sum: [u64; 2],
    pub rating_count: [u64; 2],
}
#[inline]
fn add(v: &mut u64, n: u64) -> Result<()> {
    *v = v.checked_add(n).ok_or(QueryError::ResourceLimit)?;
    Ok(())
}
impl ExplorerStats {
    fn observe(&mut self, view: &impl MetadataView) -> Result<()> {
        add(&mut self.count, 1)?;
        let counter = match view.score() {
            Fact::Value(Score::WhiteWin) => &mut self.white_wins,
            Fact::Value(Score::BlackWin) => &mut self.black_wins,
            Fact::Value(Score::Draw) => &mut self.draws,
            Fact::Value(Score::BothLost) => &mut self.both_lost,
            Fact::Value(Score::Unfinished) => &mut self.unfinished,
            Fact::Value(Score::Unknown) => {
                return Err(QueryError::Undecodable(
                    "unknown score must be a missing or undecodable fact",
                ));
            }
            Fact::Missing => &mut self.unscored,
            Fact::Undecodable => return Err(QueryError::Undecodable("explorer score")),
            Fact::Unsupported => return Err(QueryError::Unsupported("explorer score")),
        };
        add(counter, 1)?;
        for (i, f) in [NumberField::WhiteElo, NumberField::BlackElo]
            .into_iter()
            .enumerate()
        {
            match view.number(f) {
                Fact::Value(v) if v > 0 => {
                    add(&mut self.rating_sum[i], u64::from(v))?;
                    add(&mut self.rating_count[i], 1)?;
                }
                Fact::Value(_) | Fact::Missing => {}
                Fact::Undecodable => return Err(QueryError::Undecodable("explorer rating")),
                Fact::Unsupported => return Err(QueryError::Unsupported("explorer rating")),
            }
        }
        Ok(())
    }
}
/// Full exact aggregate over the selected snapshot, plus a bounded stable
/// ranked ID page over the same matching records. Pagination never changes
/// the aggregate or its total. Cursor binds target, metadata query and snapshot.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExplorerRow {
    pub id: GameId,
    pub ply: u32,
    pub next: Option<u16>,
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ExplorerPage {
    pub rows: Vec<ExplorerRow>,
    pub snapshot: Snapshot,
    pub continuations: BTreeMap<Option<u16>, ExplorerStats>,
    pub total: u64,
    pub page: Page,
}
/// Aggregate identity excludes ranking and pagination. Consumers may retain
/// these owned statistics while the same source/snapshot/filter/target holds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpeningStatistics {
    pub snapshot: Snapshot,
    pub selection: Query,
    pub target: ExactPosition,
    pub continuations: BTreeMap<Option<u16>, ExplorerStats>,
    pub total: u64,
}
impl OpeningStatistics {
    pub fn matches(&self, snapshot: Snapshot, query: &Query, target: &ExactPosition) -> bool {
        self.snapshot == snapshot
            && self.selection == query.clone().with_sort(Sort::Id)
            && &self.target == target
    }
}
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct OpeningRows {
    pub snapshot: Snapshot,
    pub rows: Vec<ExplorerRow>,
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
/// Borrowed cancellation; checked before validation/IO and between records,
/// and by native replay at its usual bounded polling points.
#[derive(Clone, Copy, Default)]
pub struct Cancellation<'a>(pub Option<&'a (dyn Fn() -> bool + Sync)>);
impl Cancellation<'_> {
    pub fn check(self) -> Result<()> {
        if self.0.is_some_and(|f| f()) {
            Err(QueryError::Cancelled)
        } else {
            Ok(())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn required_annotation_inventory_is_enforced_before_execution() {
        use crate::annotation::{Criterion, Inventory, Predicate, Scope};
        let query = Query::new(Expr::atom(RecordAtom::Annotation(Predicate {
            scope: Scope::Any,
            criterion: Criterion::Any,
        })))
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
                    .find(|m| m.from().0 == from && m.to().0 == to)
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
        impl MetadataView for Facts {
            fn text(&self, _: TextField) -> Fact<&str> {
                Fact::Missing
            }
            fn number(&self, f: NumberField) -> Fact<u32> {
                match f {
                    NumberField::WhiteElo => self.1,
                    NumberField::BlackElo => self.2,
                    _ => None,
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
        let p = e.finish();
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
        let next = next.finish();
        assert_eq!(next.page.ids, vec![GameId(1)]);
        assert_eq!(next.total, p.total);
        assert_eq!(next.continuations, p.continuations);
    }

    #[test]
    fn portable_rating_and_eco_ranges() {
        struct Header(Fact<u32>, Fact<u32>, Fact<EcoCode>);
        impl MetadataView for Header {
            fn text(&self, _: TextField) -> Fact<&str> {
                Fact::Missing
            }
            fn number(&self, f: NumberField) -> Fact<u32> {
                match f {
                    NumberField::WhiteElo => self.0,
                    NumberField::BlackElo => self.1,
                    _ => Fact::Missing,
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
        assert!(q.references(Field::Number(NumberField::WhiteElo)));
        assert!(q.references(Field::Number(NumberField::BlackElo)));
        assert!(!q.references(Field::EcoCode));
        struct OneRating;
        impl Capabilities for OneRating {
            fn field(&self, f: Field) -> bool {
                f != Field::Number(NumberField::BlackElo)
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
        assert!(MetadataAtom::Date(DateRange::default()).validate().is_err());
        struct Typed;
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
        let result = collector.finish();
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
            crate::metadata::Ending::Mate,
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
        let cursor = collector.finish().next.unwrap();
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
        let page = count.finish();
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
        let page = p.finish();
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
            p.finish(),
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
