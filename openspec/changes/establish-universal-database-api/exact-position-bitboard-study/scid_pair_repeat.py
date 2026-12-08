import random, statistics as s, subprocess, json, os
from pathlib import Path
rng=random.Random(983711)
cpu=3 if 3 in os.sched_getaffinity(0) else min(os.sched_getaffinity(0))
runs=[]
arms={'A':'scid-A','A2':'scid-A','B':'scid-B'}
golden=None
for i in range(12):
    order=list(arms);rng.shuffle(order)
    row={}
    for arm in order:
        d=json.loads(subprocess.check_output(['taskset','-c',str(cpu),'./'+arms[arm],'scid/gtest/res_database.si4'],text=True))
        result=(d['certified'],d['bytes'],[(w['target'],w['operation'],w['matches']) for w in d['workloads']])
        if golden is None:golden=result
        assert result==golden
        row[arm]=d
    runs.append(row)
    Path('scid-pair-repeat.json').write_text(json.dumps(runs,indent=2)+'\n')
    print('completed pair',i+1,flush=True)
summary=[]
for n,(target,op,matches) in enumerate(golden[2]):
    for mode in ['plain','prepared']:
        medians={arm:[s.median(v['ns'] for v in row[arm]['workloads'][n]['samples'] if v['mode']==mode and v['pair']>0) for row in runs] for arm in arms}
        stats={}
        for arm,vals in medians.items():
            ratios=[b/a for a,b in zip(medians['A'],vals)]
            bs=sorted(s.median(rng.choices(ratios,k=len(ratios))) for _ in range(3000))
            stats[arm]={'median_ns':s.median(vals),'ratio':s.median(ratios),'ci95':[bs[75],bs[2925]]}
        summary.append(dict(target=target,operation=op,mode=mode,matches=matches,stats=stats))
        print(target,op,mode,stats['A2']['ratio'],stats['B']['ratio'],stats['B']['ci95'])
Path('scid-summary-repeat.json').write_text(json.dumps(summary,indent=2)+'\n')
