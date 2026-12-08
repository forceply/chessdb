import random, statistics as s, subprocess, json, os
from pathlib import Path
rng=random.Random(143772)
cpu=min(os.sched_getaffinity(0))
out=[]
for name,arms in [
    ('home-pawns',{'A':('B','key-pawns'),'A2':('B','key-pawns'),'B':('B','direct-pawns')}),
    ('runtime-role',{'A':('B','key-piece'),'A2':('B','key-piece'),'B':('B','direct-piece')}),
    ('match',{'A':('A','match'),'A2':('A','match'),'B':('B','match')}),
    ('mixed-match',{'A':('A','mixed-match'),'A2':('A','mixed-match'),'B':('B','mixed-match')})
]:
    samples={k:[] for k in arms}
    for i in range(30):
        order=list(arms);rng.shuffle(order)
        for arm in order:
            exe,mode=arms[arm]
            val=int(subprocess.check_output(['taskset','-c',str(cpu),'./'+exe,mode],text=True))
            samples[arm].append(val)
    stats={}
    for arm,vals in samples.items():
        ratios=[b/a for a,b in zip(samples['A'],vals)]
        bs=sorted(s.median(rng.choices(ratios,k=len(ratios))) for _ in range(3000))
        stats[arm]={'median_ns':s.median(vals),'ratio':s.median(ratios),'ci95':[bs[75],bs[2925]]}
    out.append(dict(case=name,cpu=cpu,samples=samples,stats=stats))
    Path('pair.json').write_text(json.dumps(out,indent=2)+'\n')
    print(name,stats,flush=True)
