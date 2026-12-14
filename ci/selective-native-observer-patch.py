#!/usr/bin/env python3
"""Disposable adapter for the coordinator's exact native observer experiment."""
from pathlib import Path
import sys
root=Path(sys.argv[1]);mode=sys.argv[2]
assert mode in ('workloads','selective','events')
p=root/'crates/plybyte-native/examples/coordinator_combined.rs'
s=p.read_text()
if mode=='workloads':
    marker='    let cases = ['
    assert s.count(marker)==1
    s=s.replace(marker,'''    let mut mcond = q::MaterialCondition::default();
    mcond.white.queens = Some(q::Count::exactly(0));
    mcond.black.queens = Some(q::Count::exactly(0));
    let exists = |atom| q::Expr::atom(q::RecordAtom::Exists(q::PositionSearch::new(
        q::Expr::atom(atom),
        q::Window::new(1, u16::MAX, 1, MoveNumbering::Relative, m).unwrap(),
    ).unwrap()));
    let material = exists(q::BoardAtom::Material(mcond));
    let fragment = exists(q::BoardAtom::Fragment(q::FragmentCondition::new(
        chessdb::parse::parse_fragment("Nf3").unwrap(),
    )));
'''+marker)
    s=s.replace('        ("negative", middle_q.clone().negate()),','        ("material", material.clone()),\n        ("fragment-material", fragment.and(material)),\n        ("negative", middle_q.clone().negate()),')
    s=s.replace('                    | "negative"','                    | "material"\n                    | "fragment-material"\n                    | "negative"',1)
    p.write_text(s)
    sys.exit(0)
p=root/'crates/plybyte-native/src/unified_api.rs'
s=p.read_text()
if mode=='selective':
    a=s.index('    fn execute_query_page_access(')
    b=s.index('        let snap = q::Snapshot',a)
    assert 'let plan = chessdb_exec::query::ReplayPlan::new' in s[a:b]
    s=s[:b]+'''        // Keep the coordinator's established hybrid fallback for shapes
        // outside the newly qualified native mainline ID lane. Other
        // callers retain their existing summary choice.
        let use_summary = use_summary && (!_hybrid || plan.supports_mainline_id_observer());
'''+s[b:]
    a=s.index('    fn replay_shared_words(')
    b=s.index('        let board = start.board()?;',a)+len('        let board = start.board()?;')
    s=s[:b]+'''
        // No extra untrusted suffix skipping: match the existing checked
        // native observer's endpoint and stop scope. Do not admit custom
        // starts, branch, persistence, annotation, or terminal queries.
        if reuse_material && start == Start::Standard && state.supports_mainline_id_observer() {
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
'''+s[b:]
else:
    a=s.index('            for (i, bytes) in words.chunks_exact(2).enumerate()')
    s=s[:a]+'''            // Diagnostic only: upstream source is not accepted for
            // publication. Use the actual checked event primitive only
            // where material epochs are demanded and exact bounds absent.
            // The existing selected query is prefix-validating; this
            // neither grants certification nor changes full-validation
            // callers. Cancellation/errors never return a partial page.
            if state.prefers_material_events() {
                use gigachess::replay::{Flow, research::replay_checked_prefix};
                let mut failure = None;
                let result = replay_checked_prefix(&board, words, true, |post,event,ply| {
                    let decision = (|| {
                        c.check()?;
                        state.advance_event(event);
                        state.observe_mainline_id_board_and_stop(post,labels,id,ply as u32)
                            .map_err(shared_query_error)
                    })();
                    match decision {
                        Ok(true) => Flow::Break,
                        Ok(false) => Flow::Continue,
                        Err(e) => { failure = Some(e); Flow::Break }
                    }
                });
                if let Some(error) = failure { return Err(error); }
                let (_, count)=result.map_err(|_|bad("illegal shared moves2"))?;
                c.check()?;
                RESEARCH_EVENT_RECORDS.fetch_add(1,std::sync::atomic::Ordering::Relaxed);
                return Ok(count as u64+1);
            }
'''+s[a:]
    s+='''

// Research timing includes one relaxed increment per event-consumed record.
// The receipt distinguishes the actual event lane from merely linked code.
static RESEARCH_EVENT_RECORDS: std::sync::atomic::AtomicU64 =
    std::sync::atomic::AtomicU64::new(0);
pub fn research_event_records() -> u64 {
    RESEARCH_EVENT_RECORDS.load(std::sync::atomic::Ordering::Relaxed)
}
'''
p.write_text(s)
if mode=='events':
    p=root/'crates/plybyte-native/examples/coordinator_combined.rs'
    s=p.read_text()
    marker='''                let t = Instant::now();
                let p = if native_observer'''
    assert s.count(marker)==1
    s=s.replace(marker,'''                let events_before = plybyte_native::unified_api::research_event_records();
'''+marker)
    marker='''"next":next,"replayed":p.diagnostics.replayed_records'''
    assert s.count(marker)==1
    s=s.replace(marker,marker+''',"event_records":plybyte_native::unified_api::research_event_records()-events_before''')
    p.write_text(s)
