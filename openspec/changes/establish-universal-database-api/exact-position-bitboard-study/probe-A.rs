//! Diagnostic microbenchmark. Key offsets are historical baseline only.
use chessdb::query::ExactPosition;
use gigachess::{Board, Color, Role};
use std::{hint::black_box, time::Instant};
#[inline(never)]
fn key_pawns(p: &ExactPosition) -> u16 {
    let key = p.key();
    let w = (u64::from_le_bytes(key[..8].try_into().unwrap()) >> 8) as u8;
    let b = (u64::from_le_bytes(key[48..56].try_into().unwrap()) >> 48) as u8;
    u16::from(w.reverse_bits()) << 8 | u16::from(b.reverse_bits())
}
#[inline(never)]
fn direct_pawns(p: &ExactPosition) -> u16 {
    let w = (key_piece(p, Color::White, Role::Pawn) >> 8) as u8;
    let b = (key_piece(p, Color::Black, Role::Pawn) >> 48) as u8;
    u16::from(w.reverse_bits()) << 8 | u16::from(b.reverse_bits())
}
#[inline(never)]
fn selected_piece(p: &ExactPosition, c: Color, r: Role) -> u64 {
    key_piece(p, c, r)
}
#[inline(never)]
fn key_piece(p: &ExactPosition, c: Color, r: Role) -> u64 {
    let key = p.key();
    let i = ((if c == Color::White { 0 } else { 6 }) + r.index()) * 8;
    u64::from_le_bytes(key[i..i + 8].try_into().unwrap())
}
#[inline(never)]
fn matches(p: &ExactPosition, b: &Board) -> bool {
    p.holds(b)
}
fn main() {
    let mode = std::env::args().nth(1).unwrap();
    let mut rng = 4321u64;
    let mut positions = Vec::with_capacity(8192);
    let mut b = Board::startpos();
    while positions.len() < 8192 {
        let p = ExactPosition::from_board(&b);
        let c = if rng & 1 == 0 {
            Color::White
        } else {
            Color::Black
        };
        let r = [
            Role::Pawn,
            Role::Knight,
            Role::Bishop,
            Role::Rook,
            Role::Queen,
            Role::King,
        ][((rng >> 32) % 6) as usize];
        assert_eq!(key_pawns(&p), direct_pawns(&p));
        assert_eq!(key_piece(&p, c, r), selected_piece(&p, c, r));
        positions.push((p, b, c, r));
        let ms = b.legal_moves();
        if ms.is_empty() || positions.len() % 96 == 0 {
            b = Board::startpos();
            continue;
        }
        rng = rng.wrapping_mul(6364136223846793005).wrapping_add(1);
        let m = ms[(rng >> 32) as usize % ms.len()];
        b.play_checkered(m).unwrap();
    }
    let mut times = vec![];
    for i in 0..10 {
        let t = Instant::now();
        let mut sum = 0u64;
        for _ in 0..64 {
            for (idx, (p, b, c, r)) in black_box(&positions).iter().enumerate() {
                let v = match mode.as_str() {
                    "key-pawns" => key_pawns(p) as u64,
                    "direct-pawns" => direct_pawns(p) as u64,
                    "key-piece" => key_piece(p, *c, *r),
                    "direct-piece" => selected_piece(p, *c, *r),
                    "match" => matches(p, b) as u64,
                    "mixed-match" => matches(p, &positions[(idx + 1) % positions.len()].1) as u64,
                    _ => panic!("mode"),
                };
                sum = sum.wrapping_add(v);
            }
        }
        let ns = t.elapsed().as_nanos();
        black_box(sum);
        if i >= 2 {
            times.push(ns)
        }
    }
    times.sort_unstable();
    println!("{}", (times[3] + times[4]) / 2);
}
