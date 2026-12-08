//! Experimental extraction of CBVault v0.4.0's compiled position matcher.
//! Original source: cbvault query/position.rs, contributor Tulio Vianna and
//! maintainer integration (MIT), revision 09326bbcd8232ac766ff0d5530d38267db956930.
//! Compile the canonical FragmentCondition. Native replay
//! and branch traversal stay in the caller.
use chessdb::query::{FragmentCondition, Result};
use chessdb::{Fragment, Man};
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
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Oriented {
    look_for: Masks,
    or: Option<Masks>,
    exclude: Masks,
}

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

pub use chessdb::matcher::{material_holds, pawns_hold};
