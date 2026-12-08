// Compare every packed word against the existing canonical validator on
// independently generated and adversarial legal starting positions.
use gigachess::{Board, Move, Variant, fen::parse_fen_with_variant};

fn check(board: &Board) {
    let mut canonical = [false; 65536];
    for m in board.legal_moves() {
        canonical[usize::from(m.word())] = true;
    }
    for word in 0..=u16::MAX {
        let mv = Move::from_word(word);
        let mut candidate = *board;
        let actual = candidate.play(mv).is_ok();
        let expected = if mv == Move::NULL {
            let mut reference = *board;
            reference.play(mv).is_ok()
        } else {
            canonical[usize::from(word)]
        };
        assert_eq!(actual, expected, "packed word {word:04x}");
    }
}

#[test]
fn checked_application_matches_canonical_move_words() {
    check(&Board::startpos());
    for (s, v) in [
        ("4k3/1p6/8/3P4/3b4/8/2N5/4K3 w - - 0 19", Variant::Standard),
        ("4k3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", Variant::Standard),
        ("4k3/8/8/8/3pP3/8/8/4K3 b - e3 0 1", Variant::Standard),
        ("4k3/P7/8/8/8/8/8/4K3 w - - 0 1", Variant::Standard),
        ("4k3/8/8/8/8/8/7p/4K3 b - - 0 1", Variant::Standard),
        ("r3k2r/8/8/8/8/8/8/R3K2R w KQkq - 0 1", Variant::Standard),
        (
            "rkrbbqnn/pppppppp/8/8/8/8/PPPPPPPP/RKRBBQNN w ACac - 0 1",
            Variant::Chess960,
        ),
        ("4k3/8/8/8/8/8/4r3/4K3 w - - 0 1", Variant::Standard),
        ("k3r3/8/8/3pP3/8/8/8/4K3 w - d6 0 1", Variant::Standard),
    ] {
        check(&parse_fen_with_variant(s, v).unwrap());
    }
    let mut seed = 0x4e31_47a1_2759_a899u64;
    let mut checked = 0;
    for _ in 0..16 {
        let mut b = Board::startpos();
        for ply in 0..128 {
            if ply % 4 == 0 {
                check(&b);
                checked += 1;
            }
            let moves = b.legal_moves();
            if moves.is_empty() {
                break;
            }
            seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
            b.play(moves[(seed >> 32) as usize % moves.len()]).unwrap();
        }
    }
    assert!(checked > 400);
}
