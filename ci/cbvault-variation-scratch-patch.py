#!/usr/bin/env python3
"""Exact-source research patch; reuse branch arenas across records."""
from pathlib import Path
import sys
p=Path(sys.argv[1])/'crates/cbvault/src/query/native.rs'
s=p.read_text()
for fn,nextfn in [('fn scan_ids_fast_with_plan(', 'fn scan_ids('),('fn scan_ids(', 'pub fn prepare_opening(')]:
    a=s.index(fn); b=s.index(nextfn,a+len(fn))
    t=s[a:b]; old='let mut replay = crate::bridge::search::SelectedReplay::new(self.db);'
    assert t.count(old)==1
    t=t.replace(old,old+'\n        let mut branch_scratch = BranchScratch::default();')
    t=t.replace('replay_mainline(&mut replay, h, st, cancel)?','replay_mainline(&mut replay, h, st, cancel, &mut branch_scratch)?').replace('replay_mainline(&mut replay, h, &mut state, cancel)?','replay_mainline(&mut replay, h, &mut state, cancel, &mut branch_scratch)?')
    s=s[:a]+t+s[b:]
old='replay_mainline(&mut crate::bridge::search::SelectedReplay::new(self.db), h, &mut state, cancel)?'
assert s.count(old)==1
s=s.replace(old,old.replace('cancel)?','cancel, &mut BranchScratch::default())?'))
a=s.index('struct Branch {'); b=s.index('impl ReplaySink',a)
t=s[a:b]
t=t.replace('    path: Vec<u32>,\n    base: u32,\n    prefix: Vec<q::Persistence>,','    path_start: usize,\n    prefix_start: usize,\n    base: u32,',1)
t=t.replace("struct ReplaySink<'state, 'plan, 'cancel> {",'''#[derive(Default)]
struct BranchScratch {
    path: Vec<u32>,
    pending: Vec<Branch>,
    pre: Vec<q::Persistence>,
    paths: Vec<u32>,
    prefixes: Vec<q::Persistence>,
}
impl BranchScratch {
    fn reset(&mut self) {
        self.path.clear();
        self.pending.clear();
        self.pre.clear();
        self.paths.clear();
        self.prefixes.clear();
    }
}
struct ReplaySink<'state, 'plan, 'cancel> {''')
t=t.replace('    path: Vec<u32>,\n    last: Option<Board>,\n    pending: Vec<Branch>,\n    pre: Vec<q::Persistence>,','    last: Option<Board>,\n    scratch: &\'state mut BranchScratch,')
s=s[:a]+t+s[b:]
a=s.index('impl ReplaySink');b=s.index('/// Zero-allocation stack-resident',a)
t=s[a:b]
t=t.replace('variation: &self.path','variation: &self.scratch.path').replace('self.state.save_prefix(&mut self.pre)','self.state.save_prefix(&mut self.scratch.pre)')
x=t.index('        let Some(path) = crate::bridge::alternative_path');y=t.index('\n    }\n    fn resume',x)
t=t[:x]+'''        let sc = &mut self.scratch;
        let path_start = sc.paths.len();
        // Same path and overflow rules as bridge::alternative_path.
        if local == 0 && !sc.path.is_empty() {
            let Some(last) = sc.path.last().and_then(|n| n.checked_add(1)) else {
                self.error = Some(q::QueryError::ResourceLimit);
                return;
            };
            sc.paths.extend_from_slice(&sc.path);
            *sc.paths.last_mut().expect("nonempty path") = last;
        } else {
            if sc.path.len() >= 256 {
                self.error = Some(q::QueryError::ResourceLimit);
                return;
            }
            sc.paths.extend_from_slice(&sc.path);
            sc.paths.extend([local, 0]);
        }
        let prefix_start = sc.prefixes.len();
        sc.prefixes.extend_from_slice(&sc.pre);
        sc.pending.push(Branch { path_start, prefix_start, base });'''+t[y:]
x=t.index('        let Some(branch) = self.pending.pop()');y=t.index('        self.ply = branch.base;',x)
t=t[:x]+'''        let sc = &mut self.scratch;
        let Some(branch) = sc.pending.pop() else {
            self.error = Some(q::QueryError::Backend("native query execution"));
            return;
        };
        if let Err(e) = self.state.restore_prefix(&sc.prefixes[branch.prefix_start..]) {
            self.error = Some(e);
            return;
        }
        sc.prefixes.truncate(branch.prefix_start);
        sc.path.clear();
        sc.path.extend_from_slice(&sc.paths[branch.path_start..]);
        sc.paths.truncate(branch.path_start);
'''+t[y:]
s=s[:a]+t+s[b:]
a=s.index('fn replay_mainline(');b=s.index('\n#[derive(Default)]\nstruct Fields',a)
t=s[a:b].replace("    cancel: q::Cancellation<'_>,\n) -> Result<()> {","    cancel: q::Cancellation<'_>,\n    scratch: &mut BranchScratch,\n) -> Result<()> {\n    scratch.reset();")
t=t.replace('        path: Vec::new(),\n        last: None,\n        pending: Vec::new(),\n        pre: Vec::new(),','        last: None,\n        scratch,')
s=s[:a]+t+s[b:]
assert 'self.pending.pop()' not in s[a:b]
p.write_text(s)
