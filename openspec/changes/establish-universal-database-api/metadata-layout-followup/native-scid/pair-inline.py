import json, os, random, statistics as s, subprocess
from pathlib import Path
rng=random.Random(53781)
cpu=3 if 3 in os.sched_getaffinity(0) else min(os.sched_getaffinity(0))
fixture='/tmp/chessdb-exact-bench/scid/gtest/res_database.si4'
out=[]
for mode in ['borrowed','owned']:
    arms={'C':'C','C2':'C','D':'D','F':'F'}
    samples={a:[] for a in arms}
    rejects=None
    for i in range(15):
        order=list(arms);rng.shuffle(order)
        for arm in order:
            p=subprocess.run(['taskset','-c',str(cpu),'./'+arms[arm],fixture,mode],capture_output=True,text=True,check=True)
            row=json.loads(p.stdout)
            if rejects is None: rejects=p.stderr
            assert rejects==p.stderr
            samples[arm].append(row)
        assert len({(samples[a][-1]['records'],samples[a][-1]['rejected'],samples[a][-1]['digest']) for a in arms})==1
    stats={}
    for arm,rows in samples.items():
        ratios=[b['ns']/a['ns'] for a,b in zip(samples['C'],rows)]
        bs=sorted(s.median(rng.choices(ratios,k=len(ratios))) for _ in range(3000))
        stats[arm]={'median_ns':s.median(r['ns'] for r in rows),'ratio':s.median(ratios),'ci95':[bs[75],bs[2925]],'allocs':rows[0]['allocs'],'bytes':rows[0]['bytes']}
    out.append(dict(mode=mode,cpu=cpu,stats=stats,samples=samples,rejections=rejects))
    Path('pair-inline.json').write_text(json.dumps(out,indent=2)+'\n')
    print(mode,stats,flush=True)
