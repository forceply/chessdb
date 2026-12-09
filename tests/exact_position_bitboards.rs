use chessdb::query::ExactPosition;
use gigachess::{Board, Color, Role, Variant, fen::parse_fen_with_variant};
const COLORS: [Color; 2] = [Color::White, Color::Black];
const ROLES: [Role; 6] = [
    Role::Pawn,
    Role::Knight,
    Role::Bishop,
    Role::Rook,
    Role::Queen,
    Role::King,
];
fn check(board: &Board) {
    let exact = ExactPosition::from_board(board);
    let key = exact.key();
    for (c, color) in COLORS.into_iter().enumerate() {
        for (r, role) in ROLES.into_iter().enumerate() {
            let i = (c * 6 + r) * 8;
            assert_eq!(exact.piece_bb(color, role), board.piece_bb(color, role));
            // Historical layout oracle, deliberately confined to regression tests.
            assert_eq!(
                exact.piece_bb(color, role),
                u64::from_le_bytes(key[i..i + 8].try_into().unwrap())
            );
        }
    }
    assert!(exact.holds(board));
    assert_eq!(exact, exact.clone());
    assert_eq!(exact.key(), key);
}
fn fen(s: &str, variant: Variant) -> Board {
    parse_fen_with_variant(s, variant).unwrap()
}
#[test]
fn asymmetric_custom_chess960_and_ep() {
    check(&Board::startpos());
    for (s, v) in [
        ("4k3/1p6/8/3P4/3b4/8/2N5/4K3 w - - 0 19", Variant::Standard),
        ("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", Variant::Standard),
        ("4k3/8/8/8/8/8/8/4K3 b - - 0 1", Variant::Chess960),
        (
            "rkrbbqnn/pppppppp/8/8/8/8/PPPPPPPP/RKRBBQNN w ACac - 0 1",
            Variant::Chess960,
        ),
        ("4k3/8/QQ6/8/8/7n/7p/4K3 b - - 0 1", Variant::Standard),
    ] {
        check(&fen(s, v))
    }
}
#[test]
fn promotion_and_ep_transitions() {
    for role in [Role::Knight, Role::Bishop, Role::Rook, Role::Queen] {
        for (s, from, to) in [
            ("4k3/P7/8/8/8/8/8/4K3 w - - 0 1", 48, 56),
            ("4k3/8/8/8/8/8/7p/4K3 b - - 0 1", 15, 7),
        ] {
            let mut b = fen(s, Variant::Standard);
            check(&b);
            let mv = b
                .legal_moves()
                .iter()
                .copied()
                .find(|m| {
                    (m.from().index() as u8) == from
                        && (m.to().index() as u8) == to
                        && ((m.word() >> 12) & 7) == role.index() as u16
                })
                .unwrap();
            b.play_checkered(mv).unwrap();
            check(&b);
        }
    }
    for (s, from, to) in [
        ("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", 36, 43),
        ("4k3/8/8/8/3pP3/8/8/4K3 b - e3 0 1", 27, 20),
    ] {
        let mut b = fen(s, Variant::Standard);
        check(&b);
        let mv = b
            .legal_moves()
            .iter()
            .copied()
            .find(|m| (m.from().index() as u8) == from && (m.to().index() as u8) == to)
            .unwrap();
        b.play_checkered(mv).unwrap();
        check(&b);
    }
}
#[test]
fn deterministic_legal_replay() {
    let mut rng = 0x3b1a_7cde_4521_9112u64;
    let mut positions = 0;
    for _ in 0..64 {
        let mut b = Board::startpos();
        for _ in 0..128 {
            check(&b);
            positions += 1;
            let m = b.legal_moves();
            if m.is_empty() {
                break;
            }
            rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
            let mv = m[(rng >> 32) as usize % m.len()];
            b.play_checkered(mv).unwrap();
        }
    }
    assert!(positions > 6000);
}

#[test]
fn typed_identity_state_matches_board_and_preserves_key_wire() {
    use chessdb::query::ExactPosition;
    use gigachess::{Board, Color, Role, Variant, fen::parse_fen_with_variant};
    for b in [
        Board::startpos(),
        parse_fen_with_variant("k7/8/8/5pP1/8/8/8/7K w - f6 0 1", Variant::Chess960).unwrap(),
        parse_fen_with_variant("4k3/8/8/8/8/8/8/RK1R4 w DA - 0 1", Variant::Chess960).unwrap(),
        parse_fen_with_variant("4k3/8/8/8/8/8/8/4K3 b - - 0 1", Variant::Standard).unwrap(),
    ] {
        let p = ExactPosition::from_board(&b);
        assert_eq!(p.turn(), b.turn());
        assert_eq!(p.variant(), b.variant());
        assert_eq!(p.castling_rights(), b.castling_rights());
        assert_eq!(p.en_passant(), b.legal_en_passant());
        assert_eq!(p.castling_rook(4), None);
        assert_eq!(p.castling_rook(255), None);
        let mut expected = [0u8; 104];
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
                let at = 8 * (6 * c + r);
                assert_eq!(p.piece_bb(color, role), b.piece_bb(color, role));
                expected[at..at + 8].copy_from_slice(&b.piece_bb(color, role).to_le_bytes());
            }
        }
        expected[96..100].copy_from_slice(&[
            u8::from(b.turn() == Color::Black),
            u8::from(b.is_chess960()),
            b.castling_rights(),
            b.legal_en_passant().map_or(64, |s| s.index() as u8),
        ]);
        for i in 0..4u8 {
            let rook = (b.castling_rights() & (1 << i) != 0).then(|| b.castling_rook_square(i));
            assert_eq!(p.castling_rook(i), rook);
            expected[100 + i as usize] = rook.map_or(64, |s| s.index() as u8);
        }
        assert_eq!(p.key(), expected);
    }
}
