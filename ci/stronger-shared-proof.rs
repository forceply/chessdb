use chessdb::query::{BoardAtom, ExactPosition, Expr};
use chessdb_exec::query::{CompiledBoard, ExactPositionProbe, ExactProbeResult};
use gigachess::fen::parse_fen;
#[test]
fn joint_promotion_budget_reaches_shared_query_consumers() {
    // One pawn cannot supply both a missing knight and queen. Individual
    // role deficits are within one pawn, but their sum is not.
    let start = parse_fen("7k/8/8/8/8/8/P7/1R2K3 w - - 0 1").unwrap();
    let target = parse_fen("7k/8/8/8/8/8/8/1NQ1K3 w - - 0 1").unwrap();
    let identity = ExactPosition::from_board(&target);
    let compiled = CompiledBoard::new(&Expr::atom(BoardAtom::Exact(identity.clone()))).unwrap();
    assert!(compiled.future_impossible(&start));
    assert!(!compiled.future_impossible(&target));
    let probe = ExactPositionProbe::new(&identity);
    assert_eq!(
        probe.state().observe_board(&start),
        ExactProbeResult::Impossible
    );
    assert_eq!(
        probe.state().observe_board(&target),
        ExactProbeResult::Match
    );
}
