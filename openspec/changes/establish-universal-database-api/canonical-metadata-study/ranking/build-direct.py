import os,pathlib,subprocess,json
p=pathlib.Path(__file__).parent
env=dict(os.environ,CARGO_INCREMENTAL='0',CARGO_BUILD_JOBS='2')
for arm,root in [('A','chessdb-review-remediation'),('B','chessdb-canonical-metadata-authority')]:
    env['CARGO_TARGET_DIR']=str(p/('target-'+arm))
    out=subprocess.check_output(['cargo','+1.97.1','build','--release','--locked','--lib','-p','chessdb','-p','chessdb-exec','--message-format=json'],cwd='/home/debian/worktrees/'+root,env=env,text=True)
    libs={}
    for line in out.splitlines():
        d=json.loads(line)
        if d.get('reason')=='compiler-artifact':
            for f in d.get('filenames',[]):
                if f.endswith('.rlib'):libs[d['target']['name']]=f
    args=['rustc','+1.97.1','--edition=2024','-O','--crate-name','rank_probe','-L','dependency='+env['CARGO_TARGET_DIR']+'/release/deps']
    for name in ['chessdb','gigachess','chessdb_exec']:args+=['--extern',name+'='+libs[name]]
    subprocess.run([*args,str(p/('direct-'+arm+'.rs')),'-o',str(p/("D"+arm))],check=True)
