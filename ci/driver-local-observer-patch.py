#!/usr/bin/env python3
"""Optional driver-local observer policy; pinned to coordinator PlyByte 6be4970.

Requires ChessDB Exec 0c993c1 (existing contiguous observer APIs).
No new shared policy methods, no upstream replay-research dependency.
Apply ONLY in disposable qualification checkout. Not a released adapter.
"""
from pathlib import Path
import sys
p=Path(sys.argv[1])/"crates/plybyte-native/src/unified_api.rs"
s=p.read_text()
def once(old,new):
    global s
    assert s.count(old)==1,old
    s=s.replace(old,new,1)
i=s.index("struct SharedWalk<'data,")
s=s[:i]+'''// Query-shape policy only. Shared plan construction has already checked
// capabilities. No proof about stored bytes, trust or membership is made.
// Do this once per query, not once per record or move.
fn research_local_observer_shape(
    q: &chessdb::query::Query,
    plan: &chessdb_exec::query::ReplayPlan,
) -> bool {
    use chessdb::query::{Expr, RecordAtom, Projection, VariationScope};
    fn shape(e: &Expr<RecordAtom>) -> bool {
        match e {
            Expr::True | Expr::False | Expr::Atom(RecordAtom::Metadata(_)) => true,
            Expr::Atom(RecordAtom::Exists(p)) =>
                p.window.scope() == VariationScope::Mainline && p.window.length() == 1,
            Expr::All(v) | Expr::Any(v) => v.iter().all(shape),
            Expr::Not(x) => shape(x),
            _ => false,
        }
    }
    q.projection() == Projection::Ids
        && plan.needs_replay()
        && !plan.is_terminal()
        && !plan.needs_checkers()
        && !plan.needs_variations()
        && plan.annotation_demand().is_none()
        && shape(q.expression())
}

'''+s[i:]
i=s.index("    fn execute_query_page_access(")
j=s.index("        let snap = q::Snapshot",i)
assert "ReplayPlan::new" in s[i:j]
s=s[:j]+'''        // Opt-in hybrid-native path only. Existing normal, ordered,
        // witness, and replay-control paths retain their previous policies.
        let selective = _hybrid && optimize && use_summary
            && research_local_observer_shape(query, &plan);
        let use_summary = use_summary && (!_hybrid || selective);
'''+s[j:]
once("self.replay_shared_words(id, start, words, &mut state, c, use_summary)?",
     "self.replay_shared_words(id, start, words, &mut state, c, use_summary, selective)?")
once("                                use_summary,\n                            )?",
     "                                use_summary,\n                                selective,\n                            )?")
once("self.replay_shared_record(id, view.id_and_plies().1, &mut state, c, reuse_material)?;",
     "self.replay_shared_record(id, view.id_and_plies().1, &mut state, c, reuse_material, false)?;")
i=s.index("    fn replay_shared_record(")
j=s.index("    pub fn visit_records(",i)
part=s[i:j]
assert part.count("        reuse_material: bool,\n    ) -> Result<u64>")==2
part=part.replace("        reuse_material: bool,\n    ) -> Result<u64>","        reuse_material: bool,\n        selective: bool,\n    ) -> Result<u64>")
part=part.replace("self.replay_shared_words(id, start, words, state, c, reuse_material)",
                  "self.replay_shared_words(id, start, words, state, c, reuse_material, selective)")
marker="        let board = start.board()?;"
assert part.count(marker)==1
part=part.replace(marker,marker+'''
        // Exact same checked prefix validation and stop contract as the
        // existing native observer. No special lane for custom starts.
        // Do not permit a half-word tail to be silently ignored.
        if selective && start == Start::Standard {
            if words.len() % 2 != 0 {
                return Err(bad("truncated shared moves2"));
            }
            let labels = MoveLabels::new(&board);
            let mut board = board;
            let mut observed = 1u64;
            c.check()?;
            if state.observe_mainline_id_board_and_stop(&board, labels, id, 0)
                .map_err(shared_query_error)? {
                c.check()?;
                return Ok(observed);
            }
            for (i, bytes) in words.chunks_exact(2).enumerate() {
                let word = u16::from_le_bytes([bytes[0],bytes[1]]);
                state.advance_move(&board, word);
                board.play_fast(gigachess::Move::from_word(word))
                    .map_err(|_|bad("illegal shared moves2"))?;
                c.check()?;
                observed += 1;
                if state.observe_mainline_id_board_and_stop(&board, labels, id, (i+1) as u32)
                    .map_err(shared_query_error)? {
                    break;
                }
            }
            c.check()?;
            return Ok(observed);
        }
''')
s=s[:i]+part+s[j:]
s+='''
#[cfg(test)]
mod research_local_observer_policy_tests {
    use super::*;
    #[test]
    fn policy_is_narrow_and_keeps_shared_validation() {
        use chessdb::query as q;
        let main=q::VariationScope::Mainline;
        let exact=q::BoardAtom::Exact(q::ExactPosition::from_board(&gigachess::Board::startpos()));
        let mut material=q::MaterialCondition::default();
        material.white.queens=Some(q::Count::exactly(0));
        let make=|atom, length, scope| q::Expr::atom(q::RecordAtom::Exists(q::PositionSearch::new(
            q::Expr::atom(atom),
            q::Window::new(1,100,length,chessdb::MoveNumbering::Relative,scope).unwrap()
        ).unwrap()));
        let check=|query:&q::Query| {
            let plan=chessdb_exec::query::ReplayPlan::new(query,&NativeQueryCapabilities::page()).unwrap();
            research_local_observer_shape(query,&plan)
        };
        let expr=make(exact.clone(),1,main);
        assert!(check(&q::Query::new(expr.clone())));
        assert!(check(&q::Query::new(expr.clone().negate())));
        assert!(check(&q::Query::new(expr.clone().or(make(q::BoardAtom::Material(material),1,main)))));
        assert!(!check(&q::Query::new(q::Expr::True)));
        assert!(!check(&q::Query::new(make(exact.clone(),2,main))));
        assert!(!check(&q::Query::new(make(exact,1,q::VariationScope::AllVariations))));
        // Witness requests are already preflighted through a different
        // driver entry point and never receive the selective flag.
    }
}
'''
p.write_text(s)
