import os, pathlib, subprocess,json
p=pathlib.Path(__file__).parent
source=(p/'probe.rs').read_text()
env=dict(os.environ,CARGO_TARGET_DIR='/tmp/chessdb-extraction-bench/target',CARGO_INCREMENTAL='0',CARGO_BUILD_JOBS='2')
for arm,root in [('A','chessdb-review-remediation'),('B','chessdb-exact-position')]:
    env['CARGO_TARGET_DIR']=str(p/('target-'+arm))
    out=subprocess.check_output(['cargo','+1.97.1','build','--release','--locked','--lib','-p','chessdb','--message-format=json'],cwd='/home/debian/worktrees/'+root,env=env,text=True)
    libs={}
    for line in out.splitlines():
        d=json.loads(line)
        if d.get('reason')=='compiler-artifact':
            for f in d.get('filenames',[]):
                if f.endswith('.rlib'): libs[d['target']['name']]=f
    src=source
    if arm=='A':
        src=src.replace('p.piece_bb(Color::White, Role::Pawn)','key_piece(p, Color::White, Role::Pawn)').replace('p.piece_bb(Color::Black, Role::Pawn)','key_piece(p, Color::Black, Role::Pawn)').replace('p.piece_bb(c, r)','key_piece(p, c, r)')
    f=p/('probe-'+arm+'.rs');f.write_text(src)
    args=['rustc','+1.97.1','--edition=2024','-O','--crate-name','exact_probe','-L','dependency='+env['CARGO_TARGET_DIR']+'/release/deps']
    for n in ['chessdb','gigachess']:args+=['--extern',n+'='+libs[n]]
    subprocess.run([*args,str(f),'-o',str(p/arm)],check=True)
