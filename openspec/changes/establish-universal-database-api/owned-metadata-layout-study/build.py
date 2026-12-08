import os, pathlib, subprocess,json
p=pathlib.Path(__file__).parent
source=(p/'probe.rs').read_text()
env=dict(os.environ,CARGO_INCREMENTAL='0',CARGO_BUILD_JOBS='2')
for arm,root in [('A','chessdb-review-remediation'),('B','chessdb-inline-scalar-metadata')]:
    env['CARGO_TARGET_DIR']=str(p/('target-'+arm))
    out=subprocess.check_output(['cargo','+1.97.1','build','--release','--locked','--lib','-p','chessdb','--message-format=json'],cwd='/home/debian/worktrees/'+root,env=env,text=True)
    libs={}
    for line in out.splitlines():
        d=json.loads(line)
        if d.get('reason')=='compiler-artifact':
            for f in d.get('filenames',[]):
                if f.endswith('.rlib'):libs[d['target']['name']]=f
    src=source
    if arm=='A':
        src=src.replace('extra.details_mut().','extra.').replace('attributes.additional=extra;','attributes.additional=Some(Box::new(extra));')
    f=p/('probe-'+arm+'.rs');f.write_text(src)
    args=['rustc','+1.97.1','--edition=2024','-O','--crate-name','metadata_probe','-L','dependency='+env['CARGO_TARGET_DIR']+'/release/deps']
    for name in ['chessdb','gigachess']:args+=['--extern',name+'='+libs[name]]
    subprocess.run([*args,str(f),'-o',str(p/arm)],check=True)
