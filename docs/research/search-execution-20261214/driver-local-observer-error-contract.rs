// Inject only after driver-local-observer-patch.py on coordinator 6be4970.
// Test the real native adapter, not a duplicate replay implementation.
#[cfg(test)]
mod research_local_observer_error_contract {
    use super::*;
    use chessdb::{
        metadata::{Fact as SharedFact, MetadataView, NumberField, TextField},
        query as q,
    };
    use gigachess::{Board, Move, Square};
    use std::sync::atomic::{AtomicUsize, Ordering};

    struct Empty;
    impl MetadataView for Empty {
        fn text(&self, _: TextField) -> SharedFact<&str> {
            SharedFact::Unsupported
        }
        fn number(&self, _: NumberField) -> SharedFact<u32> {
            SharedFact::Unsupported
        }
    }
    impl chessdb_exec::query::EvaluationView for Empty {}

    // Deterministic reached-poll cancellation, not a timing race.
    struct StopAt {
        calls: AtomicUsize,
        limit: usize,
    }
    impl QueryCancel for StopAt {
        fn check(&self) -> Result<()> {
            if self.calls.fetch_add(1, Ordering::Relaxed) >= self.limit {
                let c = Cancel::default();
                c.cancel();
                return c.check();
            }
            Ok(())
        }
    }
    fn bytes(words: &[Move]) -> Vec<u8> {
        words.iter().flat_map(|m| m.word().to_le_bytes()).collect()
    }
    fn mv(from: &str, to: &str) -> Move {
        Move::new(
            Square::from_alg(from).unwrap(),
            Square::from_alg(to).unwrap(),
            None,
        )
    }
    fn query(target: &Board, length: u16, negated: bool) -> q::Query {
        let expr = q::Expr::atom(q::RecordAtom::Exists(
            q::PositionSearch::new(
                q::Expr::atom(q::BoardAtom::Exact(q::ExactPosition::from_board(target))),
                q::Window::new(
                    1,
                    100,
                    length,
                    chessdb::MoveNumbering::Relative,
                    q::VariationScope::Mainline,
                )
                .unwrap(),
            )
            .unwrap(),
        ));
        q::Query::new(if negated { expr.negate() } else { expr })
    }

    #[test]
    fn reached_corruption_stop_and_cancel_match_native_contract() {
        let root =
            plybyte_index::create_scratch_dir(&std::env::temp_dir(), "observer-contract").unwrap();
        struct Cleanup(std::path::PathBuf);
        impl Drop for Cleanup {
            fn drop(&mut self) {
                let _ = std::fs::remove_dir_all(&self.0);
            }
        }
        let _cleanup = Cleanup(root.clone());
        let db = UnifiedLab::open(&root.join("db"), &root, Some([91; 16])).unwrap();
        let start = Board::startpos();
        let e4 = mv("e2", "e4");
        let e5 = mv("e7", "e5");
        let invalid = mv("a3", "a4");
        let mut after = start;
        after.play(e4).unwrap();
        let mut after2 = after;
        after2.play(e5).unwrap();
        let mut nullboard = start;
        nullboard.play_checkered(Move::NULL).unwrap();

        db.read(|p, c| {
            // Each input below has exact word framing. The borrowed native
            // decoder rejects framing before this inner observer entry.
            for (q, words, expected) in [
                (
                    query(&start, 1, false),
                    bytes(&[invalid]),
                    Some(q::Truth::Yes),
                ),
                (query(&after, 1, false), bytes(&[invalid]), None),
                (
                    query(&after, 1, false),
                    bytes(&[e4, invalid]),
                    Some(q::Truth::Yes),
                ),
                (query(&after2, 1, false), bytes(&[e4, invalid]), None),
                (
                    query(&after, 1, true),
                    bytes(&[e4, invalid]),
                    Some(q::Truth::No),
                ),
                (
                    query(&after2, 1, false),
                    bytes(&[e4, e5]),
                    Some(q::Truth::Yes),
                ),
                (query(&after2, 1, false), bytes(&[e4]), Some(q::Truth::No)),
                (
                    query(&nullboard, 1, false),
                    bytes(&[Move::NULL, invalid]),
                    Some(q::Truth::Yes),
                ),
                (query(&start, 1, false), Vec::new(), Some(q::Truth::Yes)),
            ] {
                let plan =
                    chessdb_exec::query::ReplayPlan::new(&q, &NativeQueryCapabilities::page())
                        .unwrap();
                assert!(research_local_observer_shape(&q, &plan));
                let mut a = plan.state();
                let mut b = plan.state();
                let old = p.replay_shared_words(
                    GameId(1),
                    Start::Standard,
                    &words,
                    &mut a,
                    c,
                    true,
                    false,
                );
                let new = p.replay_shared_words(
                    GameId(1),
                    Start::Standard,
                    &words,
                    &mut b,
                    c,
                    true,
                    true,
                );
                match (old, new, expected) {
                    (Ok(x), Ok(y), Some(truth)) => {
                        assert_eq!(x, y, "visited positions");
                        assert_eq!(a.finish(&Empty, &mut String::new()).unwrap().0, truth);
                        assert_eq!(b.finish(&Empty, &mut String::new()).unwrap().0, truth);
                    }
                    (Err(x), Err(y), None) => assert_eq!(format!("{x:?}"), format!("{y:?}")),
                    (x, y, z) => panic!("unexpected old/new/expected: {x:?} {y:?} {z:?}"),
                }
            }

            // The initial record start is not a trusted caller flag. A
            // custom start must always use the existing native observer.
            let custom = Start::Fen {
                fen: "4k3/8/8/8/8/8/8/4K3 w - - 0 1".into(),
                chess960: false,
            };
            let plan = chessdb_exec::query::ReplayPlan::new(
                &query(&custom.board().unwrap(), 1, false),
                &NativeQueryCapabilities::page(),
            )
            .unwrap();
            let (mut a, mut b) = (plan.state(), plan.state());
            assert_eq!(
                p.replay_shared_words(GameId(1), custom.clone(), &[], &mut a, c, true, false)?,
                p.replay_shared_words(GameId(1), custom, &[], &mut b, c, true, true)?
            );
            assert_eq!(
                a.finish(&Empty, &mut String::new()).unwrap().0,
                b.finish(&Empty, &mut String::new()).unwrap().0
            );

            // Pre-cancel and cancellation after root, after first move,
            // or at final publication. No successful partial result.
            let words = bytes(&[e4, e5]);
            let plan = chessdb_exec::query::ReplayPlan::new(
                &query(&after2, 1, false),
                &NativeQueryCapabilities::page(),
            )
            .unwrap();
            for limit in 0..4 {
                let cancel = StopAt {
                    calls: AtomicUsize::new(0),
                    limit,
                };
                let mut state = plan.state();
                assert!(
                    p.replay_shared_words(
                        GameId(1),
                        Start::Standard,
                        &words,
                        &mut state,
                        &cancel,
                        true,
                        true
                    )
                    .is_err(),
                    "poll {limit}"
                );
            }
            let stopped = Cancel::default();
            stopped.cancel();
            let mut state = plan.state();
            assert!(
                p.replay_shared_words(
                    GameId(1),
                    Start::Standard,
                    &words,
                    &mut state,
                    &stopped,
                    true,
                    true
                )
                .is_err()
            );
            // Prefix observer is not authorized for partial words even
            // when root would otherwise satisfy the query.
            let mut state = plan.state();
            assert!(
                p.replay_shared_words(GameId(1), Start::Standard, &[0], &mut state, c, true, true)
                    .is_err()
            );
            Ok(())
        })
        .unwrap();
        db.close();
    }
}
