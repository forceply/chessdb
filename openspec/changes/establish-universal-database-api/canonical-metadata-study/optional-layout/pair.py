import json,os,random,statistics as s,subprocess
from pathlib import Path
rng=random.Random(827881)
cpu=3 if 3 in os.sched_getaffinity(0) else min(os.sched_getaffinity(0))
arms={'A':'A','A2':'A','C':'C','D':'D','I':'I'}
out=[]
for kind in ['bare','scalar','rare']:
    for mode in ['stream','bulk','scan','clone']:
        samples={a:[] for a in arms}
        for i in range(15):
            order=list(arms);rng.shuffle(order)
            for arm in order:
                row=json.loads(subprocess.check_output(['taskset','-c',str(cpu),'./'+arms[arm],kind,mode,'100000'],text=True))
                samples[arm].append(row)
            assert len({samples[a][-1]['digest'] for a in arms})==1
        stats={}
        for arm,rows in samples.items():
            ratios=[b['ns']/a['ns'] for a,b in zip(samples['A'],rows)]
            bs=sorted(s.median(rng.choices(ratios,k=len(ratios))) for _ in range(3000))
            stats[arm]={'median_ns':s.median(r['ns'] for r in rows),'ratio':s.median(ratios),'ci95':[bs[75],bs[2925]],'allocs':rows[0]['allocs'],'bytes':rows[0]['bytes'],'record_size':rows[0]['record_size']}
        out.append(dict(kind=kind,mode=mode,cpu=cpu,stats=stats,samples=samples))
        Path('pair.json').write_text(json.dumps(out,indent=2)+'\n')
        print(kind,mode,stats,flush=True)
