//! Shared borrowed, allocation-free target-pressure matcher.
//! Transparent-battery semantics and iterative occupancy approach adapted from
//! Tulio Vianna's MIT CBVault PR #32 (84af41a98aaab2ed933565342848e5229a664012).
//! Chess geometry is supplied exclusively by GigaChess.
use chessdb::{
    attack::{AttackGeometry, AttackPattern, ForceCount},
    query::{QueryError, Result},
};
use gigachess::{Board, Color, Role, Square, geometry::attackers_with_occupancy};
const ROLES: [Role; 6] = [
    Role::Pawn,
    Role::Knight,
    Role::Bishop,
    Role::Rook,
    Role::Queen,
    Role::King,
];

#[derive(Clone, Copy, Debug)]
struct Force {
    men: [u8; 6],
    total: u32,
}
impl Force {
    fn new(f: chessdb::attack::AttackForce) -> Self {
        Self {
            men: f.men(),
            total: f.total(),
        }
    }
    #[inline]
    fn present(self, board: &Board, color: Color) -> bool {
        board.occ_color(color).count_ones() >= self.total
            && ROLES
                .iter()
                .zip(self.men)
                .all(|(&r, n)| n == 0 || (board.piece_bb(color, r)).count_ones() >= u32::from(n))
    }
    #[inline]
    fn holds(self, board: &Board, color: Color, men: u64, exact: bool) -> bool {
        let total = men.count_ones();
        (if exact {
            total == self.total
        } else {
            total >= self.total
        }) && ROLES
            .iter()
            .zip(self.men)
            .all(|(&r, n)| n == 0 || (men & board.piece_bb(color, r)).count_ones() >= u32::from(n))
    }
}

/// Validated shared pressure matcher; immutable and allocation-free per board.
#[derive(Clone, Copy, Debug)]
pub struct CompiledAttack {
    color: Color,
    role: Role,
    targets: u64,
    attackers: Force,
    defenders: Force,
    exact: bool,
    battery: bool,
}
impl CompiledAttack {
    pub fn new(pattern: &AttackPattern) -> Result<Self> {
        pattern.validate()?;
        let exact = match pattern.count() {
            ForceCount::Minimum => false,
            ForceCount::Exact => true,
            _ => return Err(QueryError::Unsupported("attack force count")),
        };
        let battery = match pattern.geometry() {
            AttackGeometry::Direct => false,
            AttackGeometry::TransparentBattery => true,
            _ => return Err(QueryError::Unsupported("attack geometry")),
        };
        Ok(Self {
            color: pattern.color(),
            role: pattern.role(),
            targets: pattern.square().map_or(u64::MAX, |s| 1 << s.index()),
            attackers: Force::new(pattern.attackers()),
            defenders: Force::new(pattern.defenders()),
            exact,
            battery,
        })
    }

    #[inline]
    pub fn holds(&self, board: &Board) -> bool {
        let mut targets = board.piece_bb(self.color, self.role) & self.targets;
        let enemy = self.color.other();
        if targets == 0
            || !self.attackers.present(board, enemy)
            || !self.defenders.present(board, self.color)
        {
            return false;
        }
        let occupied = board.occupied();
        let lines = if self.battery {
            // Only already-aiming pawns and sliders can reveal a rear slider.
            occupied
                & !(board.piece_bb(Color::White, Role::Knight)
                    | board.piece_bb(Color::Black, Role::Knight)
                    | board.piece_bb(Color::White, Role::King)
                    | board.piece_bb(Color::Black, Role::King))
        } else {
            0
        };
        while targets != 0 {
            let target = Square::new(targets.trailing_zeros() as u8);
            targets &= targets - 1;
            let pressure = aimed_at(board, target, occupied, lines);
            if self
                .attackers
                .holds(board, enemy, pressure[enemy.index()], self.exact)
                && self
                    .defenders
                    .holds(board, self.color, pressure[self.color.index()], self.exact)
            {
                return true;
            }
        }
        false
    }
}
#[inline]
fn aimed_at(board: &Board, target: Square, mut occupied: u64, lines: u64) -> [u64; 2] {
    let mut men = [0; 2];
    loop {
        let mut opened = 0;
        for color in [Color::White, Color::Black] {
            let side = &mut men[color.index()];
            let new = attackers_with_occupancy(board, target, color, occupied) & !*side;
            *side |= new;
            opened |= new & lines;
        }
        if opened == 0 {
            return men;
        }
        occupied &= !opened;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use chessdb::attack::AttackForce;

    // Independent square walk, following the explicitly documented battery rule.
    // Origin-set oracle adapted from Tulio Vianna's MIT PR #32 slow verifier.
    fn walked(board: &Board, target: Square, battery: bool) -> [u64; 2] {
        let (f, r) = (i32::from(target.file()), i32::from(target.rank()));
        let at = |file: i32, rank: i32| {
            if !(0..8).contains(&file) || !(0..8).contains(&rank) {
                return None;
            }
            let s = Square::from_coords(file as u8, rank as u8);
            Some((s, board.piece_at(s)))
        };
        let mut seen = [0; 2];
        for (df, dr) in [
            (1, 2),
            (2, 1),
            (2, -1),
            (1, -2),
            (-1, -2),
            (-2, -1),
            (-2, 1),
            (-1, 2),
        ] {
            if let Some((s, Some(p))) = at(f + df, r + dr)
                && p.role == Role::Knight
            {
                seen[p.color.index()] |= 1u64 << s.index();
            }
        }
        for (df, dr) in [
            (1, 0),
            (-1, 0),
            (0, 1),
            (0, -1),
            (1, 1),
            (1, -1),
            (-1, 1),
            (-1, -1),
        ] {
            for step in 1..8 {
                let Some((s, p)) = at(f + df * step, r + dr * step) else {
                    break;
                };
                let Some(p) = p else {
                    continue;
                };
                let diagonal = df != 0 && dr != 0;
                let aims = match p.role {
                    Role::Queen => true,
                    Role::Rook => !diagonal,
                    Role::Bishop => diagonal,
                    Role::Pawn => step == 1 && diagonal && ((dr < 0) == (p.color == Color::White)),
                    Role::King => step == 1,
                    Role::Knight => false,
                };
                if !aims {
                    break;
                }
                seen[p.color.index()] |= 1u64 << s.index();
                if !battery || p.role == Role::King {
                    break;
                }
            }
        }
        seen
    }

    #[test]
    fn independent_origin_set_oracle_for_direct_and_battery() {
        let mut random = 0x2545_f491_4f6c_dd1du64;
        let mut board = Board::startpos();
        for _ in 0..240 {
            let occupied = board.occupied();
            let lines = occupied
                & !(board.piece_bb(Color::White, Role::Knight)
                    | board.piece_bb(Color::Black, Role::Knight)
                    | board.piece_bb(Color::White, Role::King)
                    | board.piece_bb(Color::Black, Role::King));
            for target in (0..64).map(Square::new) {
                assert_eq!(
                    aimed_at(&board, target, occupied, 0),
                    walked(&board, target, false),
                    "{board:?} {target:?}"
                );
                assert_eq!(
                    aimed_at(&board, target, occupied, lines),
                    walked(&board, target, true),
                    "{board:?} {target:?}"
                );
            }
            let moves = board.legal_moves();
            if moves.is_empty() {
                board = Board::startpos();
                continue;
            }
            random ^= random << 13;
            random ^= random >> 7;
            random ^= random << 17;
            board.play(moves[(random as usize) % moves.len()]).unwrap();
        }
    }
    fn force(role: Role, n: u8) -> AttackForce {
        let mut counts = [0; 6];
        counts[role.index()] = n;
        AttackForce::new(counts, 0).unwrap()
    }
    fn compile(
        color: Color,
        role: Role,
        square: Option<&str>,
        attackers: AttackForce,
        defenders: AttackForce,
        count: ForceCount,
        geometry: AttackGeometry,
    ) -> CompiledAttack {
        let pattern = AttackPattern::new(
            color,
            role,
            square.map(|s| Square::from_alg(s).unwrap()),
            attackers,
            defenders,
            count,
            geometry,
        )
        .unwrap();
        CompiledAttack::new(&pattern).unwrap()
    }
    #[test]
    fn same_man_exact_counts_pins_and_transparent_opposite_color() {
        let fen = |s| gigachess::fen::parse_fen(s).unwrap();
        let battery = fen("7k/8/8/4n3/8/4r3/4R3/7K w - - 0 1");
        for (geom, expected) in [
            (AttackGeometry::Direct, false),
            (AttackGeometry::TransparentBattery, true),
        ] {
            assert_eq!(
                compile(
                    Color::Black,
                    Role::Knight,
                    Some("e5"),
                    force(Role::Rook, 1),
                    force(Role::Rook, 1),
                    ForceCount::Exact,
                    geom
                )
                .holds(&battery),
                expected
            );
        }
        let pinned = fen("7k/8/8/4n3/8/8/8/2r1R2K w - - 0 1");
        assert!(
            compile(
                Color::Black,
                Role::Knight,
                None,
                force(Role::Rook, 1),
                AttackForce::default(),
                ForceCount::Exact,
                AttackGeometry::Direct
            )
            .holds(&pinned)
        );
        let two = fen("7k/8/1n3p2/4n3/8/8/5B2/7K w - - 0 1");
        assert!(
            !compile(
                Color::Black,
                Role::Knight,
                None,
                force(Role::Bishop, 1),
                force(Role::Pawn, 1),
                ForceCount::Minimum,
                AttackGeometry::Direct
            )
            .holds(&two)
        );
    }
    #[test]
    fn empty_target_ep_and_promotion_multiplicity() {
        let fen = |s| gigachess::fen::parse_fen(s).unwrap();
        let ep = fen("7k/8/8/3pP3/8/8/8/7K w - d6 0 2");
        assert!(
            !compile(
                Color::Black,
                Role::Pawn,
                Some("d6"),
                force(Role::Pawn, 1),
                AttackForce::default(),
                ForceCount::Minimum,
                AttackGeometry::Direct
            )
            .holds(&ep)
        );
        assert!(
            !compile(
                Color::Black,
                Role::Pawn,
                Some("d5"),
                force(Role::Pawn, 1),
                AttackForce::default(),
                ForceCount::Minimum,
                AttackGeometry::Direct
            )
            .holds(&ep)
        );
        let mut p = fen("1r5k/P7/8/8/8/8/8/7K w - - 0 1");
        let pred = compile(
            Color::Black,
            Role::Rook,
            Some("b8"),
            force(Role::Pawn, 1),
            AttackForce::default(),
            ForceCount::Exact,
            AttackGeometry::Direct,
        );
        assert!(pred.holds(&p));
        p.play(gigachess::Move::new(
            Square::from_alg("a7").unwrap(),
            Square::from_alg("b8").unwrap(),
            Some(Role::Queen),
        ))
        .unwrap();
        assert!(!pred.holds(&p));
    }
}
