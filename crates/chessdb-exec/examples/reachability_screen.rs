//! Synthetic screening only. Both control and candidate compile this exact source.
use chessdb::query::*;
use chessdb::{GameId, MoveNumbering, OccurrenceRef};
use chessdb_exec::query::{EvaluationView, ReplayPlan};
use gigachess::{Board, Move};
use std::hint::black_box;
use std::time::Instant;

struct Caps;
impl Capabilities for Caps {
    fn field(&self, _: Field) -> bool {
        true
    }
    fn eligibility(&self, _: Eligibility) -> bool {
        true
    }
    fn sort(&self, _: Sort) -> bool {
        true
    }
    fn projection(&self, _: Projection) -> bool {
        true
    }
    fn board_atom(&self, _: &BoardAtom) -> bool {
        true
    }
    fn record_atom(&self, _: &RecordAtom) -> bool {
        true
    }
    fn variation_scope(&self, _: VariationScope) -> bool {
        true
    }
}
struct Empty;
impl MetadataView for Empty {
    fn text(&self, _: TextField) -> Fact<&str> {
        Fact::Missing
    }
    fn number(&self, _: NumberField) -> Fact<u32> {
        Fact::Missing
    }
}
impl EvaluationView for Empty {}

fn word(board: &mut Board, from: u8, to: u8) -> u16 {
    let mv = board
        .legal_moves()
        .into_iter()
        .find(|m| m.from().index() as u8 == from && m.to().index() as u8 == to)
        .unwrap();
    board.play_checkered(mv).unwrap();
    mv.word()
}
fn generated(n: usize) -> Vec<Vec<u16>> {
    let mut seed = 0x91a2b3c4d5e6f789u64;
    (0..n)
        .map(|_| {
            let mut board = Board::startpos();
            let mut words = Vec::with_capacity(48);
            for _ in 0..48 {
                let moves = board.legal_moves();
                if moves.is_empty() {
                    break;
                }
                seed ^= seed << 13;
                seed ^= seed >> 7;
                seed ^= seed << 17;
                let mv = moves.get((seed as usize) % moves.len()).copied().unwrap();
                board.play_checkered(mv).unwrap();
                words.push(mv.word());
            }
            words
        })
        .collect()
}
fn quiet(n: usize) -> Vec<Vec<u16>> {
    let mut board = Board::startpos();
    let mut line = Vec::with_capacity(48);
    for _ in 0..12 {
        for (from, to) in [(6, 21), (62, 45), (21, 6), (45, 62)] {
            line.push(word(&mut board, from, to));
        }
    }
    vec![line; n]
}
fn save(path: &str, records: &[Vec<u16>]) {
    let mut bytes = Vec::new();
    for record in records {
        bytes.extend_from_slice(&(record.len() as u16).to_le_bytes());
        for word in record {
            bytes.extend_from_slice(&word.to_le_bytes());
        }
    }
    std::fs::write(path, bytes).unwrap();
}
fn load(path: &str) -> Vec<Vec<u16>> {
    let bytes = std::fs::read(path).unwrap();
    let mut cursor = 0;
    let mut records = Vec::new();
    while cursor < bytes.len() {
        let len = u16::from_le_bytes(bytes[cursor..cursor + 2].try_into().unwrap()) as usize;
        cursor += 2;
        records.push(
            bytes[cursor..cursor + 2 * len]
                .chunks_exact(2)
                .map(|w| u16::from_le_bytes(w.try_into().unwrap()))
                .collect(),
        );
        cursor += 2 * len;
    }
    records
}
fn main() {
    let args: Vec<_> = std::env::args().collect();
    if args[1] == "generate" {
        let n = args[3].parse().unwrap();
        save(&format!("{}-random.bin", args[2]), &generated(n));
        save(&format!("{}-quiet.bin", args[2]), &quiet(n));
        return;
    }
    let case = &args[2];
    let records = load(&format!(
        "{}-{}.bin",
        args[3],
        if case == "quiet" { "quiet" } else { "random" }
    ));
    let start = Board::startpos();
    let mut target = start;
    match case.as_str() {
        "root" => {}
        "opening" | "boolean" => {
            word(&mut target, 12, 28);
        }
        "late" => {
            for &w in records[0].iter().take(32) {
                target.play_checkered(Move::from_word(w)).unwrap();
            }
        }
        "quiet" => {
            for (from, to) in [(6, 21), (62, 45), (1, 18), (57, 42)] {
                word(&mut target, from, to);
            }
        }
        _ => panic!("unknown case"),
    }
    let identity = ExactPosition::from_board(&target);
    let window = Window::new(1, 100, 1, MoveNumbering::Relative, VariationScope::Mainline).unwrap();
    let mut d4 = start;
    word(&mut d4, 11, 27);
    let d4 = ExactPosition::from_board(&d4);
    let mut nf3 = start;
    word(&mut nf3, 6, 21);
    let nf3 = ExactPosition::from_board(&nf3);
    let compile_start = Instant::now();
    let exists = |position: &ExactPosition| {
        Expr::atom(RecordAtom::Exists(
            PositionSearch::new(Expr::atom(BoardAtom::Exact(position.clone())), window).unwrap(),
        ))
    };
    let query = Query::new(if case == "boolean" {
        exists(&identity).or(exists(&d4).and(exists(&nf3).negate()))
    } else {
        exists(&identity)
    });
    let plan = ReplayPlan::new(&query, &Caps).unwrap();
    let compile_ns = compile_start.elapsed().as_nanos();
    let kernel = plan.mainline_kernel();
    let mut generic = plan.state();
    let labels = MoveLabels::new(&start);
    let mut scratch = String::new();
    let mut matches = 0u64;
    let mut digest = 0xcbf29ce484222325u64;
    let mut visited = 0u64;
    let now = Instant::now();
    for (idx, moves) in records.iter().enumerate() {
        let mut b = start;
        let found = match args[1].as_str() {
            "kernel" => {
                let mut state = kernel.as_ref().unwrap().state(&start);
                for ply in 0..=moves.len() {
                    visited += 1;
                    state.observe_board(&b, ply as u32);
                    if state.done() {
                        break;
                    }
                    if let Some(&w) = moves.get(ply) {
                        state.advance_move(&b, w);
                        b.play_checkered(Move::from_word(w)).unwrap();
                    }
                }
                state.found()
            }
            "generic" => {
                generic.reset();
                for ply in 0..=moves.len() {
                    visited += 1;
                    let next = moves.get(ply).copied();
                    generic
                        .observe_native(
                            &b,
                            labels,
                            OccurrenceRef {
                                game: GameId(idx as u64 + 1),
                                variation: &[],
                                ply: ply as u32,
                                next,
                            },
                        )
                        .unwrap();
                    if generic.decided() || generic.line_exhausted(labels, ply as u32, false) {
                        break;
                    }
                    if let Some(w) = next {
                        b.play_checkered(Move::from_word(w)).unwrap();
                    }
                }
                generic.finish(&Empty, &mut scratch).unwrap().0 == Truth::Yes
            }
            "oracle" => {
                let (mut found, mut d4_found, mut nf3_found) = (false, false, false);
                for ply in 0..=moves.len() {
                    visited += 1;
                    found |= identity.holds(&b);
                    if case == "boolean" {
                        d4_found |= d4.holds(&b);
                        nf3_found |= nf3.holds(&b);
                    }
                    if let Some(&w) = moves.get(ply) {
                        b.play_checkered(Move::from_word(w)).unwrap();
                    }
                }
                found || (case == "boolean" && d4_found && !nf3_found)
            }
            _ => panic!("unknown mode"),
        };
        if found {
            matches += 1;
            digest ^= idx as u64 + 1;
            digest = digest.wrapping_mul(0x100000001b3);
        }
        black_box(found);
    }
    let elapsed_ns = now.elapsed().as_nanos();
    println!(
        "{{\"case\":\"{}\",\"mode\":\"{}\",\"records\":{},\"matches\":{},\"digest\":\"{:016x}\",\"visited\":{},\"elapsed_ns\":{},\"compile_ns\":{}}}",
        case,
        args[1],
        records.len(),
        matches,
        digest,
        visited,
        elapsed_ns,
        compile_ns
    );
}
