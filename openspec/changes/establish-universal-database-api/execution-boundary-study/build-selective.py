import json, os, subprocess, pathlib
p=pathlib.Path(__file__).parent
base=pathlib.Path('/home/debian/worktrees/chessdb-extraction-baseline')
candidate=pathlib.Path('/home/debian/worktrees/chessdb-review-remediation')
source=(base/'openspec/changes/establish-universal-database-api/performance-regression-study/rank_probe.rs').read_text()
# The same membership test runs in every timed scan, not just fixture generation.
source=source.replace('for (id,f) in &data{p.push','for (id,f) in &data{if !selected(f){continue;} p.push')
source=source.replace('for (id,f) in black_box(&data){p.push','for (id,f) in black_box(&data){if !selected(f){continue;} p.push')
source=source.replace('data.iter().map(|(id,Facts(w,b))|','data.iter().filter(|(_,f)|selected(f)).map(|(id,Facts(w,b))|')
source=source.replace('Some(n as u64)','Some(data.iter().filter(|(_,f)|selected(f)).count() as u64)')
source=source.replace('fn main(){','#[inline(always)] fn selected(f:&Facts)->bool{(f.0 ^ f.1)&7 != 0}\nfn main(){')
env=dict(os.environ,CARGO_TARGET_DIR=str(p/'target'),CARGO_INCREMENTAL='0',CARGO_BUILD_JOBS='2',CARGO_NET_GIT_FETCH_WITH_CLI='true')
def build(root,arm,split):
    pkgs=['-p','chessdb']+(['-p','chessdb-exec'] if split else [])
    out=subprocess.check_output(['cargo','+1.97.1','build','--release','--locked','--lib','--message-format=json',*pkgs],cwd=root,env=env,text=True)
    libs={}
    for line in out.splitlines():
        d=json.loads(line)
        if d.get('reason')=='compiler-artifact':
            for f in d.get('filenames',[]):
                if f.endswith('.rlib'):
                    libs[d['target']['name']]=f
    src=source
    if split:
        src='use chessdb_exec::query::{PageCollector,ExplorerCollector,ExplorerOutput};\n'+src
        src=src.replace('p.finish()', 'p.finish().unwrap()')
    f=p/('probe-'+arm+'.rs')
    f.write_text(src)
    args=['rustc','+1.97.1','--edition=2024','-O','--crate-name','rank_probe','-L','dependency='+str(p/'target/release/deps')]
    for name in ['chessdb','gigachess']+(['chessdb_exec'] if split else []):
        args+=['--extern',name+'='+libs[name]]
    subprocess.run([*args,str(f),'-o',str(p/'bins'/('S'+arm))],check=True)
build(base,'A',False)
build(candidate,'B',True)
build(pathlib.Path("/home/debian/worktrees/chessdb-heap-remediation"),"H2",True)

build(pathlib.Path('/home/debian/worktrees/chessdb-heap-original'),'H',True)
