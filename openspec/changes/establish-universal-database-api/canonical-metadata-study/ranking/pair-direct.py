import json,random,statistics as s,subprocess,os
from pathlib import Path
rng=random.Random(143987)
cpu=3 if 3 in os.sched_getaffinity(0) else min(os.sched_getaffinity(0))
arms={'A':'DA','A2':'DA','B':'DB','G':'A'}
out=[]
for case,limit in [('filter',0),('page-first',10),('page-next',10),('explorer-first',10),('explorer-next',10),('page-first',1000),('explorer-next',1000),('page-first',0),('explorer-first',0)]:
    samples={k:[] for k in arms}
    for i in range(30):
        order=list(arms);rng.shuffle(order)
        for arm in order:
            v=int(subprocess.check_output(['taskset','-c',str(cpu),'./'+arms[arm],case,'100000',str(limit)],text=True))
            samples[arm].append(v)
    stats={}
    for arm,vals in samples.items():
        ratios=[b/a for a,b in zip(samples['A'],vals)]
        bs=sorted(s.median(rng.choices(ratios,k=len(ratios))) for _ in range(3000))
        stats[arm]={'median_ns':s.median(vals),'ratio':s.median(ratios),'ci95':[bs[75],bs[2925]]}
    out.append(dict(case=case,limit=limit,cpu=cpu,samples=samples,stats=stats))
    Path('pair-direct.json').write_text(json.dumps(out,indent=2)+'\n')
    print(case,limit,stats,flush=True)
