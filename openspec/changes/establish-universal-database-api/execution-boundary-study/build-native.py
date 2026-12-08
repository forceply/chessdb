import pathlib, subprocess, os, json
p=pathlib.Path(__file__).parent
root=pathlib.Path('/home/debian/worktrees/chessdb-specialized-collection')
src=(p/'probe-B.rs').read_text()
# This is the same selective fixture and oracle as SB. Move mode selection
# out of timed inner loops. Retain the identical initial cursor generation.
src=src.replace('use chessdb_exec::query::{PageCollector,ExplorerCollector,ExplorerOutput};','use chessdb_exec::query::{PageCollector,ExplorerCollector,ExplorerOutput,RankedPage,MatchCount,CompiledMetadata};')
a=src.index('  let (page,rows)=');b=src.index('  let ns=',a)
src=src[:a]+'''  let (page,rows)=if limit==0{
   let mut count=MatchCount::default();
   request.validated_boundary(snap,&q,if kind.starts_with("page"){None}else{Some(&target)}).unwrap();
   if !kind.starts_with("page"){black_box(CompiledMetadata::new(&q,&Caps).unwrap());}
   for (_,f) in black_box(&data){if selected(f){count.observe().unwrap();}}
   (Page{ids:Vec::new(),next:None,exact_total:Some(count.total())},None)
  }else if kind.starts_with("page"){
   let mut p=RankedPage::new(snap,&q,&request,None).unwrap();
   for (id,f) in black_box(&data){if selected(f){p.push(*id,f,()).unwrap();}}
   (p.finish().unwrap().0,None)
  }else{
   black_box(CompiledMetadata::new(&q,&Caps).unwrap());
   let mut p=RankedPage::new(snap,&q,&request,Some(&target)).unwrap();
   for (id,f) in black_box(&data){if selected(f){p.push(*id,f,ExplorerRow{id:*id,ply:513,next:Some(12)}).unwrap();}}
   let (page,rows)=p.finish().unwrap();(page,Some(rows))
  };
'''+src[b:]
src=src.replace('p.push(*id,f,()).unwrap()', 'p.push_ranked(SortKey::by_strength(*id,Some(f.0),Some(f.1)),()).unwrap()')
src=src.replace('p.push(*id,f,ExplorerRow', 'p.push_ranked(SortKey::by_strength(*id,Some(f.0),Some(f.1)),ExplorerRow')
f=p/'probe-N.rs';f.write_text(src)
env=dict(os.environ,CARGO_TARGET_DIR=str(p/'target'),CARGO_INCREMENTAL='0',CARGO_BUILD_JOBS='2')
out=subprocess.check_output(['cargo','+1.97.1','build','--release','--locked','--lib','--message-format=json','-p','chessdb','-p','chessdb-exec'],cwd=root,env=env,text=True)
libs={}
for line in out.splitlines():
 d=json.loads(line)
 if d.get('reason')=='compiler-artifact':
  for fn in d.get('filenames',[]):
   if fn.endswith('.rlib'):libs[d['target']['name']]=fn
args=['rustc','+1.97.1','--edition=2024','-O','--crate-name','rank_probe','-L','dependency='+str(p/'target/release/deps')]
for name in ['chessdb','gigachess','chessdb_exec']:args+=['--extern',name+'='+libs[name]]
subprocess.run([*args,str(f),'-o',str(p/'bins'/'SN')],check=True)
