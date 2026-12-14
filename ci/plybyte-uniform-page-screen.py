#!/usr/bin/env python3
import argparse,pathlib,json,subprocess,random,statistics,hashlib
p=argparse.ArgumentParser()
for k in ('a','a2','b','r','db','out'):p.add_argument('--'+k,required=True)
p.add_argument('--samples',type=int,default=10);a=p.parse_args()
out=pathlib.Path(a.out);out.mkdir(exist_ok=True)
arms={k:getattr(a,k.lower()) for k in ('A','A2','B','R')}
def sha(path):
 with open(path,'rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
(out/'binaries.json').write_text(json.dumps({k:sha(v) for k,v in arms.items()},indent=2))
def run(k,m):return json.loads(subprocess.check_output([arms[k],m,a.db],text=True))
def sig(r):return [v['signature'] for v in r['data']['rows']]
rng=random.Random(271);results=[]
def ci(x,y):
 ratios=[b/a for a,b in zip(x,y)]
 boot=sorted(statistics.median(rng.choices(ratios,k=len(ratios))) for _ in range(2000))
 return [boot[50],boot[1949]]
with (out/'raw.jsonl').open('w',buffering=1) as f:
 expected=sig(run('A','unverified'))
 for mode in ('unverified','verified'):
  for k in arms:
   r=run(k,mode);assert sig(r)==expected,(k,mode);f.write(json.dumps(dict(arm=k,mode=mode,audit_run=True,**r))+'\n')
 samples={k:[] for k in arms}
 for block in range(a.samples):
  order=list(arms);rng.shuffle(order)
  for k in order:
   r=run(k,'verified');assert sig(r)==expected; samples[k].append(r);f.write(json.dumps(dict(arm=k,mode='verified',block=block,**r))+'\n')
 for i,case in enumerate(('all','root','e4')):
  res={'case':case,'count':expected[i][0],'metrics':{}}
  for metric in ('counted_ns','count_ns','first_ns','next_ns'):
   times={k:[r['data']['rows'][i][metric]/1e6 for r in v] for k,v in samples.items()}
   res['metrics'][metric]={'median_ms':{k:statistics.median(v) for k,v in times.items()},'B_A_ci':ci(times['A'],times['B']),'A2_A_ci':ci(times['A'],times['A2']),'R_A_ci':ci(times['A'],times['R']),'R_B_ci':ci(times['B'],times['R'])}
  results.append(res);print(json.dumps(res),flush=True)
 receipt={'verify_median_ms':{k:statistics.median(r['data']['verify_ns']/1e6 for r in v) for k,v in samples.items()},'pin_wall_median_ms':{k:statistics.median(r['pin_wall_ns']/1e6 for r in v) for k,v in samples.items()},'results':results}
 (out/'summary.json').write_text(json.dumps(receipt,indent=2));print(json.dumps(receipt),flush=True)
