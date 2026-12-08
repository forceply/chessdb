//! Lightweight board matching and persistence primitives.
use gigachess::{Board, Color, Role};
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
