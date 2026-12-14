#!/usr/bin/env python3
"""Disposable snapshot-local proof for trivial ID selection, no storage changes."""
from pathlib import Path
import sys
p=Path(sys.argv[1])/'crates/plybyte-native/src/unified_api.rs'
s=p.read_text()
old='    research_verified: std::sync::atomic::AtomicBool,'
assert s.count(old)==1
s=s.replace(old,old+'\n    research_uniform: std::sync::atomic::AtomicU8,')
old='research_verified: std::sync::atomic::AtomicBool::new(false),'
assert s.count(old)==2
s=s.replace(old,old+'\n                research_uniform: std::sync::atomic::AtomicU8::new(0),')
a=s.index('    pub fn verify(&self, c: &Cancel) -> Result<usize> {')
b=s.index('\n}\npub struct UnifiedLab',a)
t=s[a:b]
old='        self.research_verified.store(false, std::sync::atomic::Ordering::Relaxed);'
assert t.count(old)==1
t=t.replace(old,old+'\n        self.research_uniform.store(0, std::sync::atomic::Ordering::Relaxed);\n        let mut all_games = true;\n        let mut all_standard = true;')
old='            projection::validate_game(&g, c)?;'
assert t.count(old)==1
t=t.replace(old,old+'\n            all_standard &= g.start == Start::Standard;')
old='            if let Some(a) = self.tables.attributes(self.tx, id)? {'
assert t.count(old)==1
t=t.replace(old,old+'\n                all_games &= a.kind() == RecordKind::Game;')
old='        self.research_verified.store(true, std::sync::atomic::Ordering::Relaxed);'
assert t.count(old)==1
t=t.replace(old,'        self.research_uniform.store(u8::from(all_games) | (u8::from(all_standard) << 1), std::sync::atomic::Ordering::Relaxed);\n'+old)
s=s[:a]+t+s[b:]
i=s.index('    pub(crate) fn execute_query_page(')
s=s[:i]+'''    // The full native verifier already visited every record in this exact
    // transaction. The optional uniform proof is query-specific, not a
    // persistent index or caller-asserted authorization to skip validation.
    #[inline(never)]
    fn research_uniform_page(
        &self, query: &chessdb::query::Query, request: &chessdb::query::PageRequest,
        c: &impl QueryCancel,
    ) -> Result<Option<chessdb_exec::query::MeasuredPage>> {
        use chessdb::query as q;
        if !self.research_verified.load(std::sync::atomic::Ordering::Relaxed) {
            return Ok(None);
        }
        let flags = self.research_uniform.load(std::sync::atomic::Ordering::Relaxed);
        if flags & 1 == 0 {
            return Ok(None);
        }
        let all = query == &q::Query::new(q::Expr::True);
        let root = if !all && flags & 2 != 0 {
            let window = q::Window::new(1, u16::MAX, 1, chessdb::MoveNumbering::Relative,
                q::VariationScope::Mainline).map_err(shared_query_error)?;
            let pos = q::ExactPosition::from_board(&gigachess::Board::startpos());
            let predicate = q::PositionSearch::new(q::Expr::atom(q::BoardAtom::Exact(pos)),window)
                .map_err(shared_query_error)?;
            query == &q::Query::new(q::Expr::atom(q::RecordAtom::Exists(predicate)))
        } else { false };
        if !all && !root { return Ok(None); }
        c.check()?;
        q::validate_capabilities(query, &NativeQueryCapabilities::page()).map_err(shared_query_error)?;
        let prepared = request.prepare(q::Snapshot { source: self.sid.source, generation: self.sid.generation }, query, None).map_err(shared_query_error)?;
        let resume = prepared.boundary().map(|v| key(GameId(v.id().0)));
        let mut keys = Vec::with_capacity(request.limit());
        let mut more = false;
        if !request.is_count_only() {
            let bounds = (resume.as_ref().map_or(std::ops::Bound::Unbounded, |k| std::ops::Bound::Excluded(k.as_slice())), std::ops::Bound::Unbounded);
            for row in self.tables.header.range(self.tx,&bounds).map_err(io)? {
                c.check()?;
                let (k,_) = row.map_err(io)?;
                if keys.len() == request.limit() { more=true; break; }
                keys.push(q::SortKey::by_id(GameId(u64::from_be_bytes(k.try_into().map_err(bad)?))));
            }
        }
        let total = if request.wants_total() { Some(self.count()?) } else { None };
        let mut diagnostics = chessdb_exec::query::ExecutionDiagnostics::default();
        diagnostics.header_only = all;
        diagnostics.resumed_id_scan = resume.is_some();
        diagnostics.matches = total.unwrap_or(keys.len() as u64 + u64::from(more));
        c.check()?;
        let page=prepared.finish_ordered(keys.into_iter(),more,total).map_err(shared_query_error)?;
        Ok(Some(chessdb_exec::query::MeasuredPage { page, diagnostics }))
    }

'''+s[i:]
a=s.index('    pub(crate) fn execute_query_page(')
b=s.index('        // A selected-field scan',a)
t=s[a:b]
t+='''        if optimize && use_summary && self.research_verified.load(std::sync::atomic::Ordering::Relaxed) {
            if let Some(page) = self.research_uniform_page(query,request,c)? {
                return Ok((page, Default::default()));
            }
        }
'''
s=s[:a]+t+s[b:]
p.write_text(s)
