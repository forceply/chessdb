#!/usr/bin/env python3
"""Disposable verified-pinned-snapshot adapter; no persistent certificate."""
from pathlib import Path
import sys
p=Path(sys.argv[1])/'crates/plybyte-native/src/unified_api.rs'
s=p.read_text()
a=s.index("pub struct Pinned<'a> {")
b=s.index("\n}",a)
s=s[:b]+'\n    research_verified: std::sync::atomic::AtomicBool,'+s[b:]
# Exactly two construction sites, one test and one production pin.
for marker in ['&Pinned {','let pin = Pinned {']:
    i=s.index(marker)+len(marker)
    s=s[:i]+'\n                research_verified: std::sync::atomic::AtomicBool::new(false),'+s[i:]
a=s.index('    pub fn verify(&self, c: &Cancel) -> Result<usize> {')
b=s.index('\n}\npub struct UnifiedLab',a)
t=s[a:b]
t=t.replace('        let (_, next, _, _) = self.tables.state(self.tx)?;','        self.research_verified.store(false, std::sync::atomic::Ordering::Relaxed);\n        let (_, next, _, _) = self.tables.state(self.tx)?;',1)
assert t.count('        Ok(n)')==1
t=t.replace('        Ok(n)','        c.check()?;\n        self.research_verified.store(true, std::sync::atomic::Ordering::Relaxed);\n        Ok(n)')
s=s[:a]+t+s[b:]
# Compile once per operation; only after successful verify in this exact pin.
i=s.index('    /// Prepare an owned, snapshot-bound opening explorer dataset')
s=s[:i]+'''    // Only this exact read transaction has passed the complete native verifier.
    // An unverified pin never uses this helper. No persisted or caller-asserted trust.
    fn research_probe(&self, target: &chessdb::query::ExactPosition)
        -> Option<chessdb_exec::query::ExactPositionProbe> {
        self.research_verified.load(std::sync::atomic::Ordering::Relaxed)
            .then(|| chessdb_exec::query::ExactPositionProbe::new(target))
    }

    fn research_first_hit(
        start: &Start, words: &[u8], plies: u32,
        probe: &chessdb_exec::query::ExactPositionProbe,
        c: &Cancel, mut observe: impl FnMut(),
    ) -> Result<Option<(u32, Option<u16>)>> {
        use chessdb_exec::query::ExactProbeResult::*;
        let mut board = start.board()?;
        let mut state = probe.state();
        for (ply, bytes) in words.chunks_exact(2).enumerate() {
            c.check()?;
            let word = u16::from_le_bytes([bytes[0], bytes[1]]);
            observe();
            match state.observe_board(&board) {
                Match => return Ok(Some((u32::try_from(ply).map_err(bad)?, Some(word)))),
                Impossible => return Ok(None),
                Continue => {}
            }
            state.advance_move(&board, word);
            board.play_checkered(gigachess::Move::from_word(word))
                .map_err(|_| bad("illegal explorer moves2"))?;
        }
        c.check()?;
        observe();
        Ok((state.observe_board(&board) == Match).then_some((plies, None)))
    }

'''+s[i:]
a=s.index('    pub fn shared_prepare_opening(')
b=s.index('    pub(crate) fn shared_prepared_statistics(',a)
t=s[a:b]
t=t.replace('        let standard_root = target.holds(&gigachess::Board::startpos());','        let standard_root = target.holds(&gigachess::Board::startpos());\n        let probe = self.research_probe(target);')
old='''                    } else {
                        let mut board = start.board()?;'''
new='''                    } else if let Some(probe) = &probe {
                        Self::research_first_hit(&start, words, plies, probe, c, || {})?
                    } else {
                        let mut board = start.board()?;'''
assert t.count(old)==1;t=t.replace(old,new);s=s[:a]+t+s[b:]
a=s.index('    pub fn shared_opening_output_profile(');b=s.index('    /// Prepare an owned, snapshot-bound opening explorer dataset',a)
t=s[a:b]
t=t.replace('        let standard_root = target.holds(&gigachess::Board::startpos());','        let standard_root = target.holds(&gigachess::Board::startpos());\n        let probe = self.research_probe(target);',1)
# Two consume calls (not the separate profiling control).
old='''                        target,
                        fast_root,'''
assert t.count(old)==1;t=t.replace(old,'''                        target,
                        probe.as_ref(),
                        fast_root,''')
old='''                    target,
                    fast_root,'''
assert t.count(old)==1;t=t.replace(old,'''                    target,
                    probe.as_ref(),
                    fast_root,''')
s=s[:a]+t+s[b:]
a=s.index('    fn consume_opening_view<');b=s.index('    /// Diagnostic unoptimized root scan',a)
t=s[a:b]
old='        target: &chessdb::query::ExactPosition,\n        fast_root: bool,'
assert t.count(old)==1;t=t.replace(old,'        target: &chessdb::query::ExactPosition,\n        probe: Option<&chessdb_exec::query::ExactPositionProbe>,\n        fast_root: bool,')
old='''            } else {
                let t = clock();
                let mut board = start.board()?;'''
new='''            } else if let Some(probe) = probe {
                let t = clock();
                let hit = Self::research_first_hit(&start, words, plies, probe, c, || {
                    if profile { diag.replayed_positions += 1; }
                })?;
                diag.replay_ns += elapsed(t);
                hit
            } else {
                let t = clock();
                let mut board = start.board()?;'''
assert t.count(old)==1;t=t.replace(old,new)
s=s[:a]+t+s[b:]
p.write_text(s)
