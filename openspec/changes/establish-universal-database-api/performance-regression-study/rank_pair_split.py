import json,random,statistics as s,subprocess
from pathlib import Path
rng=random.Random(1905)
arms={'A':'baseline','A2':'baseline','L':'latest','C':'compact','R':'split-count'}
out=[]
for case,limit in [('page-first',10),('page-next',10),('explorer-first',10),('explorer-next',10),('page-first',1000),('explorer-next',1000),('page-first',0),('explorer-first',0)]:
 samples={k:[] for k in arms}
 for i in range(20):
  order=list(arms);rng.shuffle(order)
  for arm in order:
   value=int(subprocess.check_output(['taskset','-c','3','bins/rank-'+arms[arm],case,'100000',str(limit)],text=True))
   samples[arm].append(value)
 stats={}
 for arm,vals in samples.items():
  ratios=[y/x for x,y in zip(samples['A'],vals)]
  bs=sorted(s.median(rng.choices(ratios,k=len(ratios))) for _ in range(3000))
  stats[arm]={'median_ns':s.median(vals),'ratio':s.median(ratios),'ci95':[bs[75],bs[2925]]}
 out.append(dict(case=case,limit=limit,stats=stats,samples=samples))
 Path('rank-pair.json').write_text(json.dumps(out,indent=2))
 print(case,limit,stats,flush=True)
