// SPDX-License-Identifier: MIT
// Copyright (c) 2026 cbvault Contributors. Material search by Tulio Vianna;
// corrections and bitboard optimization by Alexey Streltsov.
// Extracted from cbvault 252ea14d50392a7daf08a700238a60d17b584730; see LICENSE.
//! Compiled material matching and conservative bounds.
use chessdb::material::{Count, MaterialCondition, PawnFlags, TABLEBASE_MEN};
use chessdb::query::QueryError;
use gigachess::{Board, Color, Role};
/// Conservative all-position count and square coverage. Never establishes membership.
/// Necessary-condition proof ported from P3 ade6e0a.
#[derive(Clone, Copy, Debug)]
pub struct MaterialBounds {
    pub min: [i16; 12],
    pub max: [i16; 12],
    pub ever: [u64; 12],
    pub always: [u64; 12],
}
impl MaterialBounds {
    pub fn intersect_early(&mut self, ever: [u64; 12]) {
        for (i, e) in ever.into_iter().enumerate() {
            self.ever[i] &= e;
            self.max[i] = self.max[i].min(e.count_ones() as i16);
        }
    }
    // Q,R,B,N,P,minor,non-pawn total. The king is one on every
    // legal board; actual king bounds also retain conservative custom starts.
    fn counts(&self, side: usize) -> ([i16; 7], [i16; 7]) {
        let project = |v: [i16; 12]| {
            let i = side * 6;
            let (p, n, b, r, q, k) = (v[i], v[i + 1], v[i + 2], v[i + 3], v[i + 4], v[i + 5]);
            [q, r, b, n, p, b + n, k + q + r + b + n]
        };
        (project(self.min), project(self.max))
    }
}
const FILE_A: u64 = 0x0101_0101_0101_0101;
/// Files a-c.
const QUEEN_WING: u64 = 0x0707_0707_0707_0707;
/// Files f-h.
const KING_WING: u64 = 0xe0e0_e0e0_e0e0_e0e0;
const DARK: u64 = 0xaa55_aa55_aa55_aa55;
/// Index of a colour in the per-side arrays: White 0, Black 1.
const W: usize = 0;
const B: usize = 1;

/// The files of the pawns in `pawns`, one bit per file.
#[inline]
fn files(pawns: u64) -> u8 {
    let mut f = pawns;
    f |= f >> 32;
    f |= f >> 16;
    f |= f >> 8;
    f as u8
}

/// All adjacent-file squares on the same rank; never wrap at a/h.
#[inline]
fn neighbours(bits: u64) -> u64 {
    ((bits & !FILE_A) >> 1) | ((bits & !(FILE_A << 7)) << 1)
}

/// Fill along files, including the source squares.
#[inline]
fn fill_files(mut bits: u64, north: bool) -> u64 {
    if north {
        bits |= bits << 8;
        bits |= bits << 16;
        bits | (bits << 32)
    } else {
        bits |= bits >> 8;
        bits |= bits >> 16;
        bits | (bits >> 32)
    }
}

/// The squares `side`'s pawns attack.
#[inline]
fn pawn_attacks(pawns: u64, white: bool) -> u64 {
    let not_a = !FILE_A;
    let not_h = !(FILE_A << 7);
    if white {
        ((pawns & not_a) << 7) | ((pawns & not_h) << 9)
    } else {
        ((pawns & not_a) >> 9) | ((pawns & not_h) >> 7)
    }
}

/// The squares with a pawn of `pawns` strictly ahead on their file, seen by the
/// side that moves north when `white`.
#[inline]
fn behind(pawns: u64, white: bool) -> u64 {
    fill_files(if white { pawns >> 8 } else { pawns << 8 }, !white)
}

/// The whole files of `pawns`.
#[inline]
fn whole_files(pawns: u64) -> u64 {
    fill_files(pawns, true) | fill_files(pawns, false)
}

/// Whether two or more pawns stand one per file, on files without a gap.
#[inline]
fn one_chain(pawns: u64) -> bool {
    let files = u16::from(files(pawns));
    let lowest = files & files.wrapping_neg();
    pawns.count_ones() >= 2
        && pawns.count_ones() == files.count_ones()
        && (files + lowest) & files == 0
}

/// How many white pawns face a black one with neither able to capture a pawn.
/// Pawn captures are mutual: a pawn attacked by a pawn also attacks it.
#[inline]
fn locked_pawns(white: u64, black: u64) -> u32 {
    let free_to_take = |own: u64, enemy: u64, enemy_white| own & pawn_attacks(enemy, enemy_white);
    let still_white = white & !free_to_take(white, black, false);
    let still_black = black & !free_to_take(black, white, true);
    (still_white & (still_black >> 8)).count_ones()
}

/// Evaluate only requested pawn facts, with board-wide bit operations.
/// Geometry is independently checked against a square-coordinate oracle.
#[inline]
fn pawn_flags_hold(own: u64, enemy: u64, white: bool, flags: &PawnFlags) -> bool {
    if let Some(want) = flags.doubled
        && (own.count_ones() > files(own).count_ones()) != want
    {
        return false;
    }
    if let Some(want) = flags.connected
        && (own.count_ones() < 2 || one_chain(own) != want)
    {
        return false;
    }
    if let Some(want) = flags.isolated {
        // An enemy pawn on the square in front does not count: move the enemy
        // pawns one rank nearer before looking ahead.
        let nearer = if white { enemy >> 8 } else { enemy << 8 };
        let alone = own & !neighbours(whole_files(own));
        if (alone & !behind(nearer, white) != 0) != want {
            return false;
        }
    }
    if let Some(want) = flags.passed {
        // For White, enemy pawns strictly north of us exclude our square;
        // project enemy pawns south, then include adjacent files. Reverse
        // the directions for Black. The first shift excludes equal ranks.
        let blocked = behind(enemy, white);
        if (own & !(blocked | neighbours(blocked)) != 0) != want {
            return false;
        }
    }
    if let Some(want) = flags.backward {
        // Only the front pawn of each file counts, for us and the neighbours.
        // A neighbour beside or behind may defend us: project it forward.
        let front = own & !behind(own, white);
        let support = neighbours(fill_files(front, white));
        let backward = front & neighbours(whole_files(own)) & !support & !whole_files(enemy);
        if (backward != 0) != want {
            return false;
        }
    }
    true
}

/// Every count of one side: Q, R, B, N, P, minors, total.
type Counts = [i8; 7];

fn counts(board: &Board, c: Color) -> Counts {
    let n = |r: Role| board.piece_bb(c, r).count_ones() as i8;
    let (q, r, b, k, p) = (
        n(Role::Queen),
        n(Role::Rook),
        n(Role::Bishop),
        n(Role::Knight),
        n(Role::Pawn),
    );
    [q, r, b, k, p, b + k, 1 + q + r + b + k]
}

/// A [`MaterialCondition`] ready to test positions.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Material {
    query: MaterialCondition,
    white: [Option<Count>; 7],
    black: [Option<Count>; 7],
    shapes: bool,
}

impl Material {
    pub fn new(query: &MaterialCondition) -> Result<Self, QueryError> {
        query.validate()?;
        Ok(Self {
            query: query.clone(),
            white: query.white.counts(),
            black: query.black.counts(),
            shapes: !query.white.pawn_flags.is_empty() || !query.black.pawn_flags.is_empty(),
        })
    }

    /// Pure count and bishop-colour conditions are unchanged by quiet
    /// moves. Pawn geometry conditions also depend on pawn relocation.
    pub fn pawn_geometry_sensitive(&self) -> bool {
        let q = &self.query;
        self.shapes
            || q.good_bishop
            || q.bad_bishop
            || q.blocked
            || q.not_blocked
            || q.symmetric
            || q.not_symmetric
            || q.one_wing
            || q.both_wings
    }

    /// The count boxes with `us` as White and `them` as Black.
    fn count_boxes(&self, us: usize, counts: &[Counts; 2]) -> bool {
        let them = 1 - us;
        let q = &self.query;
        if q.total {
            let sum: Counts = std::array::from_fn(|i| counts[W][i] + counts[B][i]);
            if !self
                .white
                .iter()
                .zip(sum)
                .all(|(c, n)| c.is_none_or(|c| c.contains(n)))
            {
                return false;
            }
        } else {
            if !self
                .white
                .iter()
                .zip(counts[us])
                .all(|(c, n)| c.is_none_or(|c| c.contains(n)))
            {
                return false;
            }
            let black: Counts = if q.difference {
                std::array::from_fn(|i| counts[them][i] - counts[us][i])
            } else {
                counts[them]
            };
            if !self
                .black
                .iter()
                .zip(black)
                .all(|(c, n)| c.is_none_or(|c| c.contains(n)))
            {
                return false;
            }
        }
        true
    }

    /// The boxes of the right column, which name no side.
    fn structure(&self, board: &Board) -> bool {
        let q = &self.query;
        let pawns = [
            board.piece_bb(Color::White, Role::Pawn),
            board.piece_bb(Color::Black, Role::Pawn),
        ];
        let bishops = [
            board.piece_bb(Color::White, Role::Bishop),
            board.piece_bb(Color::Black, Role::Bishop),
        ];
        if q.opposite_bishops || q.even_bishops {
            if bishops[W].count_ones() != 1 || bishops[B].count_ones() != 1 {
                return false;
            }
            let same = (bishops[W] & DARK != 0) == (bishops[B] & DARK != 0);
            if same != q.even_bishops {
                return false;
            }
        }
        if q.good_bishop || q.bad_bishop {
            let kind = |side: usize| bishop_kinds(bishops[side], pawns[side], pawns[1 - side]);
            let (w, b) = (kind(W), kind(B));
            let ok = match (q.good_bishop, q.bad_bishop) {
                (true, true) => (w.0 && b.1) || (w.1 && b.0),
                (true, false) => w.0 || b.0,
                _ => w.1 || b.1,
            };
            if !ok {
                return false;
            }
        }
        if q.blocked || q.not_blocked {
            let locked = locked_pawns(pawns[W], pawns[B]);
            let others = pawns.map(|p| p.count_ones() - locked);
            let ok = if q.blocked {
                locked != 0 && others.contains(&0)
            } else {
                locked == 0 || others.iter().all(|&n| n > locked)
            };
            if !ok {
                return false;
            }
        }
        if q.symmetric || q.not_symmetric {
            let symmetric = (0..8).all(|f| {
                let column = FILE_A << f;
                (pawns[W] & column).count_ones() == (pawns[B] & column).count_ones()
            });
            if symmetric != q.symmetric {
                return false;
            }
        }
        if q.both_wings || q.one_wing {
            let all = pawns[W] | pawns[B];
            let both = all & QUEEN_WING != 0 && all & KING_WING != 0;
            if both != q.both_wings {
                return false;
            }
        }
        true
    }

    /// Whether no later position can match: men are never added, pawns only
    /// turn into pieces.
    fn hopeless_for(&self, counts: &Counts, boxes: &[Option<Count>; 7]) -> bool {
        let pawns = counts[4];
        // Pawns never grow; the pieces and the total grow only by promotion.
        (0..4).any(|i| boxes[i].is_some_and(|c| counts[i] + pawns < c.min))
            || boxes[4].is_some_and(|c| pawns < c.min)
            || boxes[5].is_some_and(|c| counts[5] + pawns < c.min)
            || boxes[6].is_some_and(|c| counts[6] + pawns < c.min)
    }
}

/// Whether one of `bishops` is good / bad: which square colour carries more
/// enemy pawns, own pawns on the favoured colour weighing two against it.
fn bishop_kinds(bishops: u64, own: u64, enemy: u64) -> (bool, bool) {
    let mut good = false;
    let mut bad = false;
    for colour in [DARK, !DARK] {
        if bishops & colour == 0 {
            continue;
        }
        let on = |pawns: u64| (pawns & colour).count_ones();
        let off = |pawns: u64| (pawns & !colour).count_ones();
        good |= on(enemy) > off(enemy) + 2 * on(own);
        bad |= off(enemy) > on(enemy) + 2 * off(own);
    }
    (good, bad)
}

impl Material {
    #[inline]
    pub fn holds(&self, board: &Board) -> bool {
        if self.query.tablebases && board.occupied().count_ones() > TABLEBASE_MEN {
            return false;
        }
        let counts = [counts(board, Color::White), counts(board, Color::Black)];
        let matches = |us: usize| {
            if !self.count_boxes(us, &counts) {
                return false;
            }
            if !self.shapes {
                return true;
            }
            let color = if us == W { Color::White } else { Color::Black };
            let own = board.piece_bb(color, Role::Pawn);
            let enemy = board.piece_bb(color.other(), Role::Pawn);
            pawn_flags_hold(own, enemy, us == W, &self.query.white.pawn_flags)
                && pawn_flags_hold(enemy, own, us != W, &self.query.black.pawn_flags)
        };
        if !(matches(W) || self.query.ignore_colours && matches(B)) {
            return false;
        }
        self.structure(board)
    }

    pub fn may_match_bounds(&self, b: &MaterialBounds) -> bool {
        if b.min.iter().zip(b.max).any(|(l, h)| *l > h) {
            return true;
        }
        let q = &self.query;
        let overlap = |r: Option<Count>, lo: i16, hi: i16| {
            r.is_none_or(|c| i16::from(c.min) <= hi && i16::from(c.max) >= lo)
        };
        let orientation = |us: usize| {
            let (l, h) = b.counts(us);
            let (tl, th) = b.counts(1 - us);
            for i in 0..7 {
                let w = self.white[i];
                let black = self.black[i];
                if q.total {
                    if !overlap(w, l[i] + tl[i], h[i] + th[i]) {
                        return false;
                    }
                } else {
                    if !overlap(w, l[i], h[i]) {
                        return false;
                    }
                    let (lo, hi) = if q.difference {
                        (tl[i] - h[i], th[i] - l[i])
                    } else {
                        (tl[i], th[i])
                    };
                    if !overlap(black, lo, hi) {
                        return false;
                    }
                }
            }
            // A positive pawn predicate implies at least one pawn;
            // doubled, backward and either form of connected at least two.
            // Nothing else is inferred from a negative pawn property.
            let pawns = |side: usize, f: PawnFlags| {
                let need =
                    if f.doubled == Some(true) || f.backward == Some(true) || f.connected.is_some()
                    {
                        2
                    } else if [f.passed, f.isolated].contains(&Some(true)) {
                        1
                    } else {
                        0
                    };
                b.max[side * 6] >= need
            };
            pawns(us, q.white.pawn_flags) && pawns(1 - us, q.black.pawn_flags)
        };
        if !(orientation(0) || q.ignore_colours && orientation(1)) {
            return false;
        }
        if q.opposite_bishops || q.even_bishops {
            for i in [2, 8] {
                if b.min[i] > 1 || b.max[i] < 1 {
                    return false;
                }
            }
            const DARK: u64 = 0xaa55_aa55_aa55_aa55;
            let w = b.ever[2];
            let black = b.ever[8];
            let dark = w & DARK != 0;
            let light = w & !DARK != 0;
            let bd = black & DARK != 0;
            let bl = black & !DARK != 0;
            if q.opposite_bishops && !(dark && bl || light && bd)
                || q.even_bishops && !(dark && bd || light && bl)
            {
                return false;
            }
        }
        // A good or bad bishop needs an enemy pawn; own pawns are optional.
        if (q.good_bishop || q.bad_bishop)
            && (b.max[2] == 0 || b.max[6] == 0)
            && (b.max[8] == 0 || b.max[0] == 0)
        {
            return false;
        }
        if q.tablebases && b.min.iter().map(|&n| i32::from(n)).sum::<i32>() > TABLEBASE_MEN as i32 {
            return false;
        }
        if q.blocked && b.ever[0] & (b.ever[6] >> 8) == 0 {
            return false;
        }
        let pawns = b.ever[0] | b.ever[6];
        if q.both_wings && (pawns & QUEEN_WING == 0 || pawns & KING_WING == 0) {
            return false;
        }
        if q.one_wing {
            let a = b.always[0] | b.always[6];
            if a & QUEEN_WING != 0 && a & KING_WING != 0 {
                return false;
            }
        }
        if q.symmetric {
            const FILE: u64 = 0x0101_0101_0101_0101;
            for f in 0..8 {
                let col = FILE << f;
                if (b.always[0] & col).count_ones() > (b.ever[6] & col).count_ones()
                    || (b.always[6] & col).count_ones() > (b.ever[0] & col).count_ones()
                {
                    return false;
                }
            }
        }
        true
    }
    /// Conservative forward impossibility; promotions are included.
    /// Never use this positive-leaf bound to reject a negated predicate.
    pub fn hopeless(&self, board: &Board) -> bool {
        let q = &self.query;
        if q.total || q.difference {
            return false;
        }
        let counts = [counts(board, Color::White), counts(board, Color::Black)];
        let as_is = self.hopeless_for(&counts[W], &self.white)
            || self.hopeless_for(&counts[B], &self.black);
        let swapped = self.hopeless_for(&counts[B], &self.white)
            || self.hopeless_for(&counts[W], &self.black);
        as_is && (!q.ignore_colours || swapped)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chessdb::material::SideMaterial;
    use gigachess::fen::parse_fen;

    fn holds(q: &MaterialCondition, fen: &str) -> bool {
        Material::new(q).unwrap().holds(&parse_fen(fen).unwrap())
    }

    fn rook_endings() -> MaterialCondition {
        let side = SideMaterial {
            queens: Some(Count::exactly(0)),
            rooks: Some(Count::exactly(1)),
            minors: Some(Count::exactly(0)),
            ..SideMaterial::default()
        };
        MaterialCondition {
            white: side,
            black: side,
            ..MaterialCondition::default()
        }
    }

    #[test]
    fn counts_minors_and_total() {
        let q = rook_endings();
        assert!(holds(&q, "6k1/5ppp/8/8/8/8/r4PPP/R5K1 w - - 0 1"));
        assert!(
            !holds(&q, "6k1/5ppp/8/8/8/8/r4PPP/RB4K1 w - - 0 1"),
            "a white bishop"
        );
        let mut q = MaterialCondition::default();
        q.white.total = Some(Count::exactly(1));
        q.black.total = Some(Count::exactly(2));
        assert!(
            !holds(&q, "4k3/4p3/8/8/8/8/4P3/4K3 w - - 0 1"),
            "the black total is the king alone"
        );
        assert!(
            holds(&q, "4k3/4p3/8/8/8/8/4P3/4K1n1 w - - 0 1"),
            "king and knight, pawns not counted"
        );
    }

    #[test]
    fn ignore_colours_difference_and_total() {
        let mut q = MaterialCondition::default();
        q.white.rooks = Some(Count::exactly(1));
        q.black.rooks = Some(Count::exactly(0));
        let black_rook = "4k3/8/8/8/8/8/r7/4K3 w - - 0 1";
        assert!(!holds(&q, black_rook));
        q.ignore_colours = true;
        assert!(holds(&q, black_rook));

        // Black has a pawn for the exchange: a rook down, a pawn up.
        let mut q = MaterialCondition {
            difference: true,
            ..MaterialCondition::default()
        };
        q.black.rooks = Some(Count::exactly(-1));
        q.black.pawns = Some(Count::exactly(1));
        assert!(holds(&q, "4k3/pp6/8/8/8/8/P7/R3K3 w - - 0 1"));
        assert!(!holds(&q, "4k3/p7/8/8/8/8/P7/R3K3 w - - 0 1"));

        let mut q = MaterialCondition {
            total: true,
            ..MaterialCondition::default()
        };
        q.white.rooks = Some(Count::exactly(2));
        assert!(
            holds(&q, "4k3/8/8/8/8/8/r7/R3K3 w - - 0 1"),
            "one rook each makes two"
        );
    }

    #[test]
    fn pawn_boxes() {
        let side = |flags: PawnFlags| MaterialCondition {
            white: SideMaterial {
                pawn_flags: flags,
                ..SideMaterial::default()
            },
            ..MaterialCondition::default()
        };
        let yes = Some(true);
        let no = Some(false);
        // White: a2 (isolated, passed), c2 c3 (doubled), e4 backward-free.
        let fen = "4k3/8/8/8/8/2P5/P1P5/4K3 w - - 0 1";
        assert!(holds(
            &side(PawnFlags {
                doubled: yes,
                ..PawnFlags::default()
            }),
            fen
        ));
        assert!(holds(
            &side(PawnFlags {
                isolated: yes,
                passed: yes,
                ..PawnFlags::default()
            }),
            fen
        ));
        assert!(!holds(
            &side(PawnFlags {
                connected: yes,
                ..PawnFlags::default()
            }),
            fen
        ));
        assert!(holds(
            &side(PawnFlags {
                doubled: no,
                ..PawnFlags::default()
            }),
            "4k3/8/8/8/8/8/PP6/4K3 w - - 0 1"
        ));
        // d3 behind c4 and e4, no black pawn on its file: backward.
        let backward = "4k3/8/8/2p5/2P1P3/3P4/8/4K3 w - - 0 1";
        assert!(holds(
            &side(PawnFlags {
                backward: yes,
                ..PawnFlags::default()
            }),
            backward
        ));
        let supported = "4k3/8/8/2p5/2P1P3/3P4/8/4K3 w - - 0 1".replace("2P1P3/3P4", "2PPP3/8");
        assert!(holds(
            &side(PawnFlags {
                backward: no,
                ..PawnFlags::default()
            }),
            &supported
        ));
    }

    #[test]
    fn backward_pawns_only_consider_adjacent_files() {
        let q = MaterialCondition {
            white: SideMaterial {
                pawn_flags: PawnFlags {
                    backward: Some(true),
                    ..PawnFlags::default()
                },
                ..SideMaterial::default()
            },
            ..MaterialCondition::default()
        };
        assert!(holds(&q, "4k3/8/8/2p5/2P1P3/3P3P/8/4K3 w - - 0 1"));
        assert!(!holds(&q, "4k3/8/8/2p5/4P3/2PP3P/8/4K3 w - - 0 1"));
        // The same geometry with colours and ranks reversed.
        let q = MaterialCondition {
            white: SideMaterial::default(),
            black: q.white,
            ..q
        };
        assert!(holds(&q, "4k3/8/3p3p/2p1p3/2P5/8/8/4K3 b - - 0 1"));
    }

    #[test]
    fn combined_total_keeps_colour_independent_pawn_boxes() {
        let mut q = MaterialCondition {
            total: true,
            ignore_colours: true,
            ..MaterialCondition::default()
        };
        q.white.pawns = Some(Count::exactly(2));
        q.white.pawn_flags.doubled = Some(true);
        let fen = "4k3/p7/p7/8/8/8/8/4K3 w - - 0 1";
        assert!(q.validate().is_ok());
        assert!(holds(&q, fen));
        q.ignore_colours = false;
        assert!(!holds(&q, fen));
        q.difference = true;
        assert!(q.validate().is_err());
    }

    #[test]
    fn signed_counts_and_open_absolute_ranges() {
        let mut q = MaterialCondition::default();
        q.white.pawns = Some(Count {
            min: i8::MIN,
            max: 8,
        });
        assert!(q.validate().is_ok());
        q.white.pawns = Some(Count::exactly(-1));
        assert!(q.validate().is_err());
        q.white.pawns = None;
        q.black.rooks = Some(Count::exactly(-1));
        assert!(q.validate().is_err());
        q.difference = true;
        assert!(q.validate().is_ok());
    }

    #[test]
    fn pawn_shapes_match_independent_coordinate_reference() {
        // The reference uses file/rank distances, not production masks/spans.
        fn reference(own: u64, enemy: u64, white: bool) -> [bool; 5] {
            let squares = |bb: u64| -> Vec<(i32, i32)> {
                (0..64)
                    .filter(|i| bb & (1u64 << i) != 0)
                    .map(|i| (i % 8, i / 8))
                    .collect()
            };
            let own = squares(own);
            let enemy = squares(enemy);
            let d = if white { 1 } else { -1 };
            let mut out = [false; 5];
            let on = |set: &[(i32, i32)], f: i32| set.iter().any(|&(x, _)| x == f);
            // The most advanced pawn of a file, by relative rank.
            let front = |f: i32| {
                own.iter()
                    .filter(|&&(x, _)| x == f)
                    .map(|&(_, y)| d * y)
                    .max()
            };
            let mut columns: Vec<i32> = own.iter().map(|&(x, _)| x).collect();
            columns.sort_unstable();
            out[2] = columns.windows(2).all(|w| w[1] == w[0] + 1);
            for &(f, r) in &own {
                let adjacent = |x: i32| (x - f).abs() == 1;
                let alone = !own.iter().any(|&(x, _)| adjacent(x));
                out[0] |= own.iter().filter(|&&(x, _)| x == f).count() > 1;
                out[1] |= !enemy
                    .iter()
                    .any(|&(x, y)| (x - f).abs() <= 1 && d * (y - r) > 0);
                out[3] |= alone && !enemy.iter().any(|&(x, y)| x == f && d * (y - r) > 1);
                out[4] |= !alone
                    && !on(&enemy, f)
                    && front(f) == Some(d * r)
                    && [f - 1, f + 1]
                        .into_iter()
                        .filter_map(front)
                        .all(|y| y > d * r);
            }
            out
        }
        let mut seed = 0x91f0_6812_468a_c51du64;
        let mut random = || {
            seed ^= seed << 13;
            seed ^= seed >> 7;
            seed ^= seed << 17;
            seed
        };
        for _ in 0..4096 {
            let own = random() & random() & random() & 0x00ff_ffff_ffff_ff00;
            let enemy = random() & random() & random() & !own & 0x00ff_ffff_ffff_ff00;
            for (own, enemy, white) in [(own, enemy, true), (enemy, own, false)] {
                if own.count_ones() < 2 {
                    continue; // Both forms of Connected fail; tested apart.
                }
                let facts = reference(own, enemy, white);
                let flags = |mask: u8, invert: bool| {
                    let want = |i: usize| (mask & (1 << i) != 0).then_some(facts[i] ^ invert);
                    PawnFlags {
                        doubled: want(0),
                        passed: want(1),
                        connected: want(2),
                        isolated: want(3),
                        backward: want(4),
                    }
                };
                for mask in 0..32 {
                    assert!(
                        pawn_flags_hold(own, enemy, white, &flags(mask, false)),
                        "own={own:016x} enemy={enemy:016x} white={white} mask={mask}"
                    );
                    if mask != 0 {
                        assert!(
                            !pawn_flags_hold(own, enemy, white, &flags(mask, true)),
                            "negated facts: own={own:016x} enemy={enemy:016x} white={white} mask={mask}"
                        );
                    }
                }
            }
        }
    }

    #[test]
    fn right_column() {
        let q = MaterialCondition {
            opposite_bishops: true,
            ..MaterialCondition::default()
        };
        assert!(
            holds(&q, "4k3/8/8/8/8/8/8/2B1Kb2 w - - 0 1"),
            "c1 is dark, f1 light"
        );
        assert!(!holds(
            &MaterialCondition {
                even_bishops: true,
                ..MaterialCondition::default()
            },
            "4k3/8/8/8/8/8/8/2B1Kb2 w - - 0 1"
        ));
        // White bishop on light squares, white pawns on dark, black on light.
        let good = "4k3/8/p1p5/8/1P1P4/8/8/4KB2 w - - 0 1";
        assert!(holds(
            &MaterialCondition {
                good_bishop: true,
                ..MaterialCondition::default()
            },
            good
        ));
        assert!(!holds(
            &MaterialCondition {
                bad_bishop: true,
                ..MaterialCondition::default()
            },
            good
        ));
        let blocked = "4k3/8/8/2pp4/2PP4/8/8/4K3 w - - 0 1";
        assert!(holds(
            &MaterialCondition {
                symmetric: true,
                ..MaterialCondition::default()
            },
            blocked
        ));
        assert!(holds(
            &MaterialCondition {
                one_wing: true,
                ..MaterialCondition::default()
            },
            blocked
        ));
        assert!(!holds(
            &MaterialCondition {
                both_wings: true,
                ..MaterialCondition::default()
            },
            blocked
        ));
    }

    #[test]
    fn hopeless_and_refusals() {
        let mut q = MaterialCondition::default();
        q.white.pawns = Some(Count { min: 3, max: 8 });
        let m = Material::new(&q).unwrap();
        assert!(m.hopeless(&parse_fen("4k3/8/8/8/8/8/PP6/4K3 w - - 0 1").unwrap()));
        assert!(!m.hopeless(&parse_fen("4k3/8/8/8/8/8/PPP5/4K3 w - - 0 1").unwrap()));
        assert!(q.validate().is_ok());
        q.white.rooks = Some(Count { min: 2, max: 1 });
        assert!(q.validate().is_err());
        assert!(matches!(
            MaterialCondition {
                blocked: true,
                not_blocked: true,
                ..MaterialCondition::default()
            }
            .validate(),
            Err(QueryError::Invalid(_))
        ));
    }

    /// The boxes of the right column that hold on `fen`, by name.
    fn boxes(fen: &str) -> Vec<&'static str> {
        type Tick = fn(&mut MaterialCondition);
        const BOXES: [(&str, Tick); 7] = [
            ("tablebases", |q| q.tablebases = true),
            ("good", |q| q.good_bishop = true),
            ("bad", |q| q.bad_bishop = true),
            ("blocked", |q| q.blocked = true),
            ("not blocked", |q| q.not_blocked = true),
            ("both wings", |q| q.both_wings = true),
            ("one wing", |q| q.one_wing = true),
        ];
        let ticked = |tick: Tick| {
            let mut q = MaterialCondition::default();
            tick(&mut q);
            holds(&q, fen)
        };
        BOXES
            .into_iter()
            .filter_map(|(name, tick)| ticked(tick).then_some(name))
            .collect()
    }

    /// `pawns` with a king each, clear of every pawn used below.
    fn with_kings(pawns: &str) -> String {
        format!("4k3/{pawns}/4K3 w - - 0 1")
    }

    #[test]
    fn blocked_and_not_blocked() {
        let state = |pawns: &str| {
            boxes(&with_kings(pawns))
                .into_iter()
                .filter(|b| b.contains("blocked"))
                .collect::<Vec<_>>()
        };
        assert_eq!(state("8/8/8/8/8/8"), ["not blocked"], "no pawns");
        assert_eq!(state("8/8/3p4/3P4/8/8"), ["blocked"]);
        // White has a pawn more, Black none but the locked one: and reversed.
        assert_eq!(state("8/8/3p4/3P4/8/7P"), ["blocked"]);
        assert_eq!(state("7p/8/3p4/3P4/8/8"), ["blocked"]);
        // One locked and one other pawn each: neither box.
        assert!(state("7p/8/3p4/3P4/8/P7").is_empty());
        // One locked and two others each: not blocked.
        assert_eq!(state("6pp/8/3p4/3P4/8/PP6"), ["not blocked"]);
        // The pawns on the d-file face each other, but may be taken.
        assert_eq!(state("8/8/3pp3/3P4/8/8"), ["not blocked"]);
        assert_eq!(state("8/8/3p4/3PP3/8/8"), ["not blocked"]);
    }

    #[test]
    fn tablebases_count_every_man() {
        assert!(boxes("4k3/pp6/8/8/8/8/PP6/R3K3 w - - 0 1").contains(&"tablebases"));
        assert!(!boxes("4k3/ppp5/8/8/8/8/PP6/R3K3 w - - 0 1").contains(&"tablebases"));
    }

    #[test]
    fn wings_leave_the_centre_files_out() {
        let wings = |pawns: &str| {
            boxes(&with_kings(pawns))
                .into_iter()
                .filter(|b| b.contains("wing"))
                .collect::<Vec<_>>()
        };
        assert_eq!(wings("8/8/8/8/8/P4P2"), ["both wings"]);
        assert_eq!(wings("5p2/8/8/8/8/2P5"), ["both wings"], "either colour");
        assert_eq!(wings("8/8/8/8/8/P3P3"), ["one wing"]);
        assert_eq!(wings("8/8/8/8/8/3P3P"), ["one wing"]);
        assert_eq!(wings("8/8/8/8/8/8"), ["one wing"], "no pawns");
    }

    #[test]
    fn bishops_weigh_own_pawns_twice() {
        let kind = |fen: &str| {
            boxes(fen)
                .into_iter()
                .filter(|b| ["good", "bad"].contains(b))
                .collect::<Vec<_>>()
        };
        // A dark-squared bishop on c1; b4, d4, f4, a3 are dark, c4, e4 light.
        assert_eq!(kind("4k3/8/8/8/1p6/8/8/2B1K3 w - - 0 1"), ["good"]);
        assert_eq!(kind("4k3/8/8/8/2p5/8/8/2B1K3 w - - 0 1"), ["bad"]);
        // Two enemy pawns on its colour, one own pawn there: even.
        assert!(kind("4k3/8/8/8/1p1p4/P7/8/2B1K3 w - - 0 1").is_empty());
        assert_eq!(kind("4k3/8/8/8/1p1p1p2/P7/8/2B1K3 w - - 0 1"), ["good"]);
        // Black's bishop is judged the same way.
        assert_eq!(kind("2b1k3/8/8/8/2P5/8/8/4K3 w - - 0 1"), ["good"]);
        // Own pawns alone say nothing.
        assert!(kind("4k3/8/8/8/1P1P4/8/8/2B1K3 w - - 0 1").is_empty());
    }

    #[test]
    fn connected_isolated_and_backward() {
        let white = |set: fn(&mut PawnFlags), pawns: &str| {
            let mut q = MaterialCondition::default();
            set(&mut q.white.pawn_flags);
            holds(&q, &with_kings(pawns))
        };
        let connected = |p| white(|f| f.connected = Some(true), p);
        let apart = |p| white(|f| f.connected = Some(false), p);
        assert!(connected("8/8/8/8/2P5/PP6"), "one chain, any ranks");
        for pawns in ["8/8/8/8/8/PP5P", "8/8/8/8/1P6/PP6", "8/8/8/8/8/P1P5"] {
            assert!(!connected(pawns) && apart(pawns), "{pawns}");
        }
        for pawns in ["8/8/8/8/8/P7", "8/8/8/8/8/8"] {
            assert!(!connected(pawns) && !apart(pawns), "{pawns}: too few");
        }
        let isolated = |p| white(|f| f.isolated = Some(true), p);
        assert!(isolated("8/8/8/3P4/8/8"));
        assert!(isolated("8/8/8/3P4/3p4/8"), "the enemy is behind");
        assert!(isolated("8/8/3p4/3P4/8/8"), "the enemy is right in front");
        assert!(!isolated("8/3p4/8/3P4/8/8"), "the enemy is further ahead");
        assert!(!isolated("8/8/8/3P4/8/2P5"));
        let backward = |p| white(|f| f.backward = Some(true), p);
        assert!(backward("8/8/8/2P5/3P4/8"));
        assert!(!backward("8/8/8/3P4/8/8"), "an isolated pawn is not");
        assert!(!backward("3p4/8/8/2P5/3P4/8"), "a closed file");
        assert!(!backward("8/8/2PP4/8/3P4/8"), "a pawn of its own ahead");
        assert!(!backward("8/8/8/2P5/3PP3/8"), "e4 stands beside");
        assert!(
            backward("8/8/4P3/2P5/3PP3/8"),
            "only e6 counts on the e-file"
        );
    }

    #[test]
    fn both_colours_follow_the_same_rules() {
        // The right column gives a position and its colour-swapped mirror the
        // same answer.
        for (fen, mirror) in [
            (
                "4k3/7p/8/3p4/3P4/8/PP6/2B1K3 w - - 0 1",
                "2b1k3/pp6/8/3p4/3P4/8/7P/4K3 b - - 0 1",
            ),
            (
                "4k3/8/8/8/1p1p1p2/P7/8/2B1K3 w - - 0 1",
                "2b1k3/8/p7/1P1P1P2/8/8/8/4K3 b - - 0 1",
            ),
            (
                "4k3/8/8/8/8/3p4/3P4/4K3 w - - 0 1",
                "4k3/3p4/3P4/8/8/8/8/4K3 b - - 0 1",
            ),
        ] {
            assert_eq!(boxes(fen), boxes(mirror), "{fen}");
        }
    }

    #[test]
    fn bounds_never_reject_a_match() {
        // One position is its own exact bound.
        let bounds = |board: &Board| {
            let roles = [
                Role::Pawn,
                Role::Knight,
                Role::Bishop,
                Role::Rook,
                Role::Queen,
                Role::King,
            ];
            let bb: [u64; 12] = std::array::from_fn(|i| {
                let color = if i < 6 { Color::White } else { Color::Black };
                board.piece_bb(color, roles[i % 6])
            });
            let n = bb.map(|b| b.count_ones() as i16);
            MaterialBounds {
                min: n,
                max: n,
                ever: bb,
                always: bb,
            }
        };
        let mut queries = Vec::new();
        for i in 0..8 {
            let mut q = MaterialCondition::default();
            *[
                &mut q.tablebases,
                &mut q.good_bishop,
                &mut q.bad_bishop,
                &mut q.blocked,
                &mut q.not_blocked,
                &mut q.both_wings,
                &mut q.one_wing,
                &mut q.ignore_colours,
            ][i] = true;
            queries.push(q);
        }
        for want in [Some(true), Some(false)] {
            for i in 0..5 {
                let mut q = MaterialCondition::default();
                let f = &mut q.white.pawn_flags;
                *[
                    &mut f.doubled,
                    &mut f.passed,
                    &mut f.connected,
                    &mut f.isolated,
                    &mut f.backward,
                ][i] = want;
                queries.push(q);
            }
        }
        for fen in [
            "4k3/8/8/8/8/8/8/4K3 w - - 0 1",
            "4k3/8/8/3p4/3P4/8/8/4K3 w - - 0 1",
            "4k3/8/8/8/8/8/P7/4K3 w - - 0 1",
            "4k3/8/8/2P5/3P4/8/8/4K3 w - - 0 1",
            "4k3/8/8/8/1p6/8/8/2B1K3 w - - 0 1",
            "2b1k3/8/8/8/2P5/8/8/4K3 w - - 0 1",
            "rnbqkbnr/pppppppp/8/8/8/8/PPPPPPPP/RNBQKBNR w KQkq - 0 1",
        ] {
            let board = parse_fen(fen).unwrap();
            for q in &queries {
                let m = Material::new(q).unwrap();
                assert!(
                    !m.holds(&board) || m.may_match_bounds(&bounds(&board)),
                    "{q:?} {fen}"
                );
            }
        }
    }
}
