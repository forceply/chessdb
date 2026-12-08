import json, random, statistics as s, subprocess, os, pathlib
rng=random.Random(87213)
arms={'A':'SA','A2':'SA','B':'SB','H':'SH','H2':'SH2'}
out=[]
cpu=min(os.sched_getaffinity(0))
cases=[('page-first',10),('page-next',10),('explorer-first',10),('explorer-next',10),('page-first',1000),('explorer-next',1000),('page-first',0),('explorer-first',0)]
for case,limit in cases:
    samples={k:[] for k in arms}
    for i in range(30):
        order=list(arms);rng.shuffle(order)
        for arm in order:
            v=int(subprocess.check_output(['taskset','-c',str(cpu),'bins/'+arms[arm],case,'100000',str(limit)],text=True))
            samples[arm].append(v)
    stats={}
    for arm,vals in samples.items():
        ratios=[y/x for x,y in zip(samples['A'],vals)]
        bs=sorted(s.median(rng.choices(ratios,k=len(ratios))) for _ in range(3000))
        stats[arm]={'median_ns':s.median(vals),'ratio':s.median(ratios),'ci95':[bs[75],bs[2925]]}
    out.append(dict(case=case,limit=limit,stats=stats,samples=samples,cpu=cpu))
    pathlib.Path('pair-selective.json').write_text(json.dumps(out,indent=2))
    print(case,limit,stats,flush=True)
