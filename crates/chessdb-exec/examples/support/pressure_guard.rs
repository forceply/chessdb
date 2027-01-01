//! Deterministic authored/generated legal replay, no database or protected data.
use chessdb::query::*;
use chessdb::{GameId, OccurrenceRef};
use chessdb_exec::query::{EvaluationView, ReplayPlan};
use gigachess::Board;
use std::alloc::{GlobalAlloc, Layout, System};
use std::hint::black_box;
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
use std::time::Instant;

struct Count;
static ALLOCS: AtomicU64 = AtomicU64::new(0);
static BYTES: AtomicU64 = AtomicU64::new(0);
#[global_allocator]
static GLOBAL: Count = Count;
unsafe impl GlobalAlloc for Count {
    unsafe fn alloc(&self, l: Layout) -> *mut u8 {
        let p = unsafe { System.alloc(l) };
        if !p.is_null() {
            ALLOCS.fetch_add(1, Relaxed);
            BYTES.fetch_add(l.size() as u64, Relaxed);
        }
        p
    }
    unsafe fn alloc_zeroed(&self, l: Layout) -> *mut u8 {
        let p = unsafe { System.alloc_zeroed(l) };
        if !p.is_null() {
            ALLOCS.fetch_add(1, Relaxed);
            BYTES.fetch_add(l.size() as u64, Relaxed);
        }
        p
    }
    unsafe fn realloc(&self, p: *mut u8, l: Layout, n: usize) -> *mut u8 {
        let p = unsafe { System.realloc(p, l, n) };
        if !p.is_null() {
            ALLOCS.fetch_add(1, Relaxed);
            BYTES.fetch_add(n as u64, Relaxed);
        }
        p
    }
    unsafe fn dealloc(&self, p: *mut u8, l: Layout) {
        unsafe { System.dealloc(p, l) }
    }
}
pub struct Empty;
impl MetadataView for Empty {
    fn text(&self, _: TextField) -> Fact<&str> {
        Fact::Missing
    }
    fn number(&self, _: NumberField) -> Fact<u32> {
        Fact::Missing
    }
}
impl EvaluationView for Empty {}
#[derive(Clone)]
pub struct Record {
    main: Vec<(Board, Option<u16>)>,
    branch: Vec<(Board, Option<u16>)>,
}
fn step(seed: &mut u64, n: usize) -> usize {
    *seed ^= *seed << 13;
    *seed ^= *seed >> 7;
    *seed ^= *seed << 17;
    (*seed as usize) % n
}
fn line(
    mut board: Board,
    seed: &mut u64,
    plies: usize,
    excluded: Option<u16>,
) -> Vec<(Board, Option<u16>)> {
    let mut out = Vec::new();
    for i in 0..plies {
        let moves = board.legal_moves();
        let choices = moves
            .into_iter()
            .filter(|m| i != 0 || Some(m.word()) != excluded)
            .collect::<Vec<_>>();
        if choices.is_empty() {
            break;
        }
        let mv = choices[step(seed, choices.len())];
        out.push((board, Some(mv.word())));
        board.play(mv).unwrap();
    }
    out.push((board, None));
    out
}
pub fn corpus() -> Vec<Record> {
    let mut seed = 0x2545f4914f6cdd1du64;
    let mut records = Vec::new();
    for i in 0..96 {
        let main = line(Board::startpos(), &mut seed, 16 + i % 16, None);
        let branch = if main.len() > 5 {
            let b = line(main[4].0, &mut seed, 8, main[4].1);
            if b.len() > 1 { b } else { Vec::new() }
        } else {
            Vec::new()
        };
        records.push(Record { main, branch });
    }
    // A real structural battery, not a simulated move sequence.
    let board = gigachess::fen::parse_fen("7k/8/8/4n3/8/4r3/4R3/7K w - - 0 1").unwrap();
    records.push(Record {
        main: vec![(board, None)],
        branch: Vec::new(),
    });
    records
}
fn mix(hash: &mut u64, n: u64) {
    *hash = (*hash ^ n).wrapping_mul(0x100000001b3);
}
pub fn run(plan: &ReplayPlan, records: &[Record], loops: usize, mode: &str) {
    // Independent input receipt from the authored/generated actual Board96
    // snapshots and outgoing words, not merely a random seed.
    let mut input_digest = 0xcbf29ce484222325u64;
    for record in records {
        for line in [&record.main, &record.branch] {
            mix(&mut input_digest, line.len() as u64);
            for (board, next) in line {
                for byte in board.to_board96().expect("valid fixture Board96") {
                    mix(&mut input_digest, u64::from(byte));
                }
                mix(&mut input_digest, u64::from(next.unwrap_or(u16::MAX)));
            }
        }
    }
    let mut state = plan.state();
    let mut checkpoint = Vec::new();
    let mut scratch = String::new();
    let mut digest = 0xcbf29ce484222325u64;
    let mut matches = 0u64;
    let mut witnesses = 0u64;
    let mut observed = 0u64;
    let specialized = if mode == "specialized" {
        Some(plan.mainline_kernel().expect("finite specialized kernel"))
    } else {
        None
    };
    // Warm identical state and pre-reserve prefix memory outside measured loop.
    state.save_prefix(&mut checkpoint);
    ALLOCS.store(0, Relaxed);
    BYTES.store(0, Relaxed);
    let now = Instant::now();
    for iter in 0..loops {
        for (ix, record) in records.iter().enumerate() {
            let game = GameId((iter * records.len() + ix + 1) as u64);
            let labels = MoveLabels::new(&record.main[0].0);
            if let Some(kernel) = specialized {
                let mut k = kernel.state(&record.main[0].0);
                for (p, (b, next)) in record.main.iter().enumerate() {
                    observed += 1;
                    k.observe(b, p as u32, *next);
                    if k.done() {
                        break;
                    }
                }
                let hit = k.found();
                matches += u64::from(hit);
                mix(&mut digest, game.0);
                mix(&mut digest, u64::from(hit));
            } else {
                state.reset();
                for (p, (b, next)) in record.main.iter().enumerate() {
                    observed += 1;
                    state
                        .observe_native(
                            b,
                            labels,
                            OccurrenceRef {
                                game,
                                variation: &[],
                                ply: p as u32,
                                next: *next,
                            },
                        )
                        .unwrap();
                    if p == 4 && mode == "branches" && !record.branch.is_empty() {
                        state.save_prefix(&mut checkpoint);
                    }
                    if mode == "generic" && state.decided() {
                        break;
                    }
                }
                if mode == "branches" && !record.branch.is_empty() {
                    state.restore_prefix(&checkpoint).unwrap();
                    let path = [4, 0];
                    state
                        .branch_root(OccurrenceRef {
                            game,
                            variation: &path,
                            ply: 4,
                            next: record.branch[0].1,
                        })
                        .unwrap();
                    for (n, (b, next)) in record.branch.iter().enumerate().skip(1) {
                        observed += 1;
                        state
                            .observe_native(
                                b,
                                labels,
                                OccurrenceRef {
                                    game,
                                    variation: &path,
                                    ply: (4 + n) as u32,
                                    next: *next,
                                },
                            )
                            .unwrap();
                    }
                }
                let (truth, ws) = state.finish(&Empty, &mut scratch).unwrap();
                let hit = truth == Truth::Yes;
                matches += u64::from(hit);
                mix(&mut digest, game.0);
                mix(&mut digest, u64::from(hit));
                witnesses += ws.len() as u64;
                for w in ws {
                    mix(&mut digest, u64::from(w.clause));
                    mix(&mut digest, u64::from(w.ply));
                    mix(&mut digest, u64::from(w.start_ply));
                    mix(&mut digest, u64::from(w.next.unwrap_or(u16::MAX)));
                    mix(&mut digest, w.variation.len() as u64);
                    for &p in &w.variation {
                        mix(&mut digest, u64::from(p));
                    }
                }
            }
        }
    }
    let ns = now.elapsed().as_nanos();
    let allocations = ALLOCS.load(Relaxed);
    let bytes = BYTES.load(Relaxed);
    black_box(digest);
    println!(
        "{{\"records\":{},\"inputDigest\":{input_digest},\"matches\":{matches},\"witnesses\":{witnesses},\"observed\":{observed},\"digest\":{digest},\"ns\":{ns},\"allocationCalls\":{allocations},\"requestedBytes\":{bytes}}}",
        loops * records.len()
    );
}
