#!/usr/bin/env python3
"""Instrument only disposable research builds. Never compare these timings."""
from pathlib import Path
import sys
driver=Path(sys.argv[1]);root=Path(__file__).resolve().parents[1]
p=driver/'crates/cbvault/src/query/native.rs'
s=p.read_text()
counter='''
// Research-only applied-move and entered-start callback counts.
use std::sync::atomic::{AtomicU64 as ResearchAtomic, Ordering::Relaxed as ResearchRelaxed};
static RESEARCH_STARTS: ResearchAtomic = ResearchAtomic::new(0);
static RESEARCH_MOVES: ResearchAtomic = ResearchAtomic::new(0);
#[doc(hidden)]
pub fn research_reset_callbacks() {
    RESEARCH_STARTS.store(0, ResearchRelaxed);
    RESEARCH_MOVES.store(0, ResearchRelaxed);
}
#[doc(hidden)]
pub fn research_callbacks() -> [u64; 2] {
    [RESEARCH_STARTS.load(ResearchRelaxed), RESEARCH_MOVES.load(ResearchRelaxed)]
}

'''
# Inject at module scope after original imports and before a known item.
i=s.index("struct OpeningSink<'a, 'c>")
s=s[:i]+counter+s[i:]
for typ,start_arg,move_arg in [('ReplaySink','b','b'),('KernelSink','b','b'),('MainlineMembership','board','board')]:
    a=s.index("impl "+typ+"<'_")
    b=s.index("impl MoveSink for "+typ,a)
    c=s.index("fn start(&mut self, "+start_arg+": &Board) -> bool {",a,b)
    c=s.index('{',c)+1
    s=s[:c]+'\n        RESEARCH_STARTS.fetch_add(1, ResearchRelaxed);'+s[c:]
    b=s.index("impl MoveSink for "+typ,a)
    c=s.index("fn played(&mut self, "+move_arg+": &Board) {",b)
    c=s.index('{',c)+1
    s=s[:c]+'\n        RESEARCH_MOVES.fetch_add(1, ResearchRelaxed);'+s[c:]
p.write_text(s)
p=driver/'crates/cbvault/src/query/mod.rs'
s=p.read_text()+'\n#[doc(hidden)]\npub use native::{research_reset_callbacks, research_callbacks};\n'
p.write_text(s)
s=(root/'ci/cbvault-execution-worker.rs').read_text()
counter='''
use std::alloc::{GlobalAlloc, Layout, System};
use std::sync::atomic::{AtomicU64, Ordering::Relaxed};
struct Meter;
static ALLOC_CALLS: AtomicU64 = AtomicU64::new(0);
static ALLOC_BYTES: AtomicU64 = AtomicU64::new(0);
fn charge(n:usize) {
    ALLOC_CALLS.fetch_add(1,Relaxed);
    ALLOC_BYTES.fetch_add(n as u64,Relaxed);
}
unsafe impl GlobalAlloc for Meter {
    unsafe fn alloc(&self,l:Layout)->*mut u8 { charge(l.size());unsafe {System.alloc(l)} }
    unsafe fn alloc_zeroed(&self,l:Layout)->*mut u8 { charge(l.size());unsafe {System.alloc_zeroed(l)} }
    unsafe fn realloc(&self,p:*mut u8,l:Layout,n:usize)->*mut u8 { charge(n);unsafe {System.realloc(p,l,n)} }
    unsafe fn dealloc(&self,p:*mut u8,l:Layout) {unsafe {System.dealloc(p,l)}}
}
#[global_allocator]
static METER:Meter=Meter;
fn allocation_snapshot()->[u64;2] {[ALLOC_CALLS.load(Relaxed),ALLOC_BYTES.load(Relaxed)]}
fn allocation_delta(s:[u64;2])->[u64;2] {
    let e=allocation_snapshot();[e[0]-s[0],e[1]-s[1]]
}
'''
s=s.replace('fn exact(moves:',counter+'\nfn exact(moves:',1)
s=s.replace('    let compile_start = Instant::now();','    let compile_alloc_start=allocation_snapshot();\n    let compile_start = Instant::now();',1)
s=s.replace('    let t = Instant::now();\n    let (ids, d)', '    let compile_alloc=allocation_delta(compile_alloc_start);\n    cbvault::query::research_reset_callbacks();\n    let query_alloc_start=allocation_snapshot();\n    let t = Instant::now();\n    let (ids, d)',1)
s=s.replace('    let elapsed_ns = t.elapsed().as_nanos();','    let elapsed_ns = t.elapsed().as_nanos();\n    let query_alloc=allocation_delta(query_alloc_start);\n    let callbacks=cbvault::query::research_callbacks();',1)
s=s.replace('\\\"replayed_records\\\":{}}}}}', '\\\"replayed_records\\\":{},\\\"compile_alloc\\\":{:?},\\\"query_alloc\\\":{:?},\\\"callbacks\\\":{:?},\\\"annotation_payload_records\\\":{},\\\"annotation_topology_records\\\":{}}}}}')
# Exact format replacement, rather than accepting an unnoticed absent counter.
if 'compile_alloc\\\"' not in s:
    old='\\\"replayed_records\\\":{}}}'
    new='\\\"replayed_records\\\":{},\\\"compile_alloc\\\":{:?},\\\"query_alloc\\\":{:?},\\\"callbacks\\\":{:?},\\\"annotation_payload_records\\\":{},\\\"annotation_topology_records\\\":{}}}'
    assert s.count(old)==1
    s=s.replace(old,new)
assert s.count('    d.replayed_records\n')==1
s=s.replace('    d.replayed_records\n','    d.replayed_records,\n    compile_alloc,query_alloc,callbacks,\n    d.annotation_payload_records.map_or("null".to_owned(),|n|n.to_string()),\n    d.annotation_topology_records.map_or("null".to_owned(),|n|n.to_string())\n')
assert 'query_alloc\\\"' in s
(driver/'crates/cbvault/examples/chessdb_exec_research.rs').write_text(s)
