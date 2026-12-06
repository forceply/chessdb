//! Experimental extraction of CBVault v0.4.0's compiled position matcher.
//! Original source: cbvault query/position.rs, contributor Tulio Vianna and
//! maintainer integration (MIT), revision 09326bbcd8232ac766ff0d5530d38267db956930.
//! Compile the canonical FragmentCondition. Native replay
//! and branch traversal stay in the caller.
use super::{Fragment, Man};
use crate::query::{FragmentCondition, Result};
use gigachess::{Board, Color, Role};

/// One board compiled for one orientation: bitboards per colour and role
/// (`[colour][role]`, colours as `Color::index`) and per colour for jokers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
struct Masks {
    pieces: [[u64; 6]; 2],
    any: [u64; 2],
}

impl Masks {
    fn of(fragment: &Fragment, flip_files: bool, flip_ranks: bool) -> Masks {
        let mut m = Masks::default();
        for &(sq, man) in &fragment.men {
            let mut sq = sq;
            if flip_files {
                sq ^= 7;
            }
            let man = if flip_ranks {
                sq ^= 56;
                man.swapped()
            } else {
                man
            };
            let bit = 1u64 << sq;
            match man {
                Man::Piece(c, r) => m.pieces[c.index()][r.index()] |= bit,
                Man::Any(c) => m.any[c.index()] |= bit,
            }
        }
        m
    }

    fn is_empty(&self) -> bool {
        self.any == [0; 2] && self.pieces.iter().all(|p| *p == [0; 6])
    }
}

#[cfg(not(feature = "active-lanes"))]
const COLOURS: [Color; 2] = [Color::Black, Color::White];
const ROLES: [Role; 6] = [
    Role::Pawn,
    Role::Knight,
    Role::Bishop,
    Role::Rook,
    Role::Queen,
    Role::King,
];

/// A fragment in one orientation.
#[cfg(not(feature = "active-lanes"))]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Oriented {
    look_for: Masks,
    or: Option<Masks>,
    exclude: Masks,
}

#[cfg(not(feature = "active-lanes"))]
impl Oriented {
    fn compile(look_for: Masks, or: Masks, exclude: Masks) -> Self {
        Self {
            look_for,
            or: (!or.is_empty()).then_some(or),
            exclude,
        }
    }
    #[inline]
    fn holds(&self, board: &Board) -> bool {
        let mut any_or = self.or.is_none();
        for c in COLOURS {
            let i = c.index();
            let own = board.occ_color(c);
            if own & self.look_for.any[i] != self.look_for.any[i] || own & self.exclude.any[i] != 0
            {
                return false;
            }
            if let Some(or) = &self.or {
                any_or |= own & or.any[i] != 0;
            }
            for r in ROLES {
                let j = r.index();
                let (need, banned) = (self.look_for.pieces[i][j], self.exclude.pieces[i][j]);
                let or_bits = self.or.as_ref().map_or(0, |o| o.pieces[i][j]);
                if need | banned | or_bits == 0 {
                    continue;
                }
                let have = board.piece_bb(c, r);
                if have & need != need || have & banned != 0 {
                    return false;
                }
                any_or |= have & or_bits != 0;
            }
        }
        any_or
    }
}

// Alternative kernel uses the exact same active-lane primitive as PlyByte.
// Fixed-size active lane list: no extra heap allocation for the compiler.
#[cfg(feature = "active-lanes")]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Oriented {
    required: [u64; 14],
    alternatives: [u64; 14],
    forbidden: [u64; 14],
    active: [usize; 14],
    count: usize,
    has_or: bool,
}
#[cfg(feature = "active-lanes")]
impl Oriented {
    fn compile(look_for: Masks, or: Masks, exclude: Masks) -> Self {
        fn lanes(m: Masks) -> [u64; 14] {
            let mut out = [0u64; 14];
            for (i, c) in [Color::White, Color::Black].into_iter().enumerate() {
                for (j, r) in ROLES.into_iter().enumerate() {
                    out[i * 6 + j] = m.pieces[c.index()][r.index()];
                }
                out[12 + i] = m.any[c.index()];
            }
            out
        }
        let required = lanes(look_for);
        let alternatives = lanes(or);
        let forbidden = lanes(exclude);
        let mut active = [0usize; 14];
        let mut count = 0;
        for i in 0..14 {
            if required[i] | alternatives[i] | forbidden[i] != 0 {
                active[count] = i;
                count += 1;
            }
        }
        Self {
            required,
            alternatives,
            forbidden,
            active,
            count,
            has_or: !or.is_empty(),
        }
    }
    #[inline]
    fn holds(&self, board: &Board) -> bool {
        holds_lanes(
            board,
            &self.required,
            &self.alternatives,
            &self.forbidden,
            &self.active[..self.count],
            self.has_or,
        )
    }
}

/// A compiled canonical fragment condition; temporal state belongs to ReplayPlan.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Pattern {
    orientations: Vec<Oriented>,
}

impl Pattern {
    pub fn new(query: &FragmentCondition) -> Result<Self> {
        query.validate()?;
        let mut orientations: Vec<Oriented> = Vec::with_capacity(4);
        let mut add = |flip_files: bool, flip_ranks: bool| {
            let o = Oriented::compile(
                Masks::of(&query.look_for, flip_files, flip_ranks),
                Masks::of(&query.alternatives, flip_files, flip_ranks),
                Masks::of(&query.exclude, flip_files, flip_ranks),
            );
            // A symmetric fragment reflects onto itself: test it once.
            if !orientations.contains(&o) {
                orientations.push(o);
            }
        };
        add(false, false);
        // The axis is the one each box names: "Vertical" reflects the files
        // across the vertical axis, "Horizontal" the ranks (and colours)
        // across the horizontal one.
        if query.mirror_vertical {
            add(true, false);
        }
        if query.mirror_horizontal {
            add(false, true);
        }
        if query.mirror_horizontal && query.mirror_vertical {
            add(true, true);
        }
        Ok(Self { orientations })
    }

    #[inline]
    pub fn holds(&self, board: &Board) -> bool {
        self.orientations.iter().any(|o| o.holds(board))
    }
}

/// P3's selective bitboard primitive. Lane order matches PlyByte's existing
/// conservative reachability summary: white roles, black roles, white and
/// black occupancy. Only the precompiled active lanes are read.
#[inline]
pub fn holds_lanes(
    board: &Board,
    required: &[u64; 14],
    alternatives: &[u64; 14],
    forbidden: &[u64; 14],
    active: &[usize],
    has_or: bool,
) -> bool {
    const COLORS: [Color; 2] = [Color::White, Color::Black];
    const ROLES: [Role; 6] = [
        Role::Pawn,
        Role::Knight,
        Role::Bishop,
        Role::Rook,
        Role::Queen,
        Role::King,
    ];
    let mut or_match = !has_or;
    for &i in active {
        let have = if i < 12 {
            board.piece_bb(COLORS[i / 6], ROLES[i % 6])
        } else {
            board.occ_color(COLORS[i - 12])
        };
        if have & required[i] != required[i] || have & forbidden[i] != 0 {
            return false;
        }
        or_match |= have & alternatives[i] != 0;
    }
    or_match
}

/// One counted-position transition; callers restore run on branch entry.
/// The move label is the move just played, not the board's next fullmove.
#[inline]
pub fn persistence(run: u16, matched: bool) -> u16 {
    if matched { run.saturating_add(1) } else { 0 }
}

/// Shared pure bitboard predicates. Role/colour selection is native to caller.
#[inline]
pub fn material_holds(board: &Board, color: Color, role: Role, min: u8, max: u8) -> bool {
    let n = board.piece_bb(color, role).count_ones();
    n >= u32::from(min) && n <= u32::from(max)
}
#[inline]
pub fn pawns_hold(board: &Board, color: Color, expected: Option<u64>) -> bool {
    expected.is_none_or(|p| p == board.piece_bb(color, Role::Pawn))
}
