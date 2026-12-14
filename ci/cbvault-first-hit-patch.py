#!/usr/bin/env python3
"""Research-only CBVault adapter patch. Refuse any unrecognized source."""
import pathlib,sys
p=pathlib.Path(sys.argv[1])/'crates/cbvault/src/query/native.rs'
s=p.read_text()
for name,end in [('pub fn prepare_opening(', 'pub fn prepared_opening_count('),('fn opening_mode(', 'pub fn visit_annotations(')]:
    i=s.index(name);j=s.index(end,i)
    t=s[i:j]
    a='let mut replay = crate::bridge::search::SelectedReplay::new(self.db);'
    b='OpeningSink { target, cancel, last: None, found: None, done: false, ply: 0 }'
    assert t.count(a)==1 and t.count(b)==1
    t=t.replace(a,'let probe = chessdb_exec::query::ExactPositionProbe::new(target);\n        '+a)
    t=t.replace(b,'OpeningSink { probe: probe.state(), cancel, pending: false, found: None, done: false, ply: 0 }')
    s=s[:i]+t+s[j:]
i=s.index("struct OpeningSink<'a, 'c>")
j=s.index('struct Branch {',i)
assert 'self.target.holds(b)' in s[i:j]
s=s[:i]+'''struct OpeningSink<'a, 'c> {
    probe: chessdb_exec::query::ExactPositionProbeState<'a>,
    cancel: q::Cancellation<'c>,
    pending: bool,
    found: Option<(u32, Option<u16>)>,
    ply: u32,
    done: bool,
}
impl OpeningSink<'_, '_> {
    fn observe(&mut self, b: &Board) {
        use chessdb_exec::query::ExactProbeResult::*;
        match self.probe.observe_board(b) {
            Match => self.pending = true,
            Impossible => self.done = true,
            Continue => {}
        }
    }
    fn start(&mut self, b: &Board) -> bool {
        self.observe(b);
        self.stopped()
    }
    fn terminal(&mut self) {
        if !self.done && self.found.is_none() && self.pending {
            self.found = Some((self.ply, None));
        }
    }
}
impl MoveSink for OpeningSink<'_, '_> {
    fn play(&mut self, b: &Board, mv: u16, _: bool) {
        if self.pending {
            self.found = Some((self.ply, Some(mv)));
        } else {
            self.probe.advance_move(b, mv);
        }
    }
    fn played(&mut self, b: &Board) {
        self.ply += 1;
        if !self.done && self.found.is_none() {
            self.observe(b);
        }
    }
    fn branch(&mut self) {}
    fn resume(&mut self) {
        self.terminal();
        self.done = true;
    }
    fn stopped(&self) -> bool {
        self.done || self.found.is_some() || self.cancel.check().is_err()
    }
    fn wants_checkers(&self) -> bool { false }
    fn wants_variation_caches(&self) -> bool { false }
}

'''+s[j:]
p.write_text(s)
