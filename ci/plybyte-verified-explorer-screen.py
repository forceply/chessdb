#!/usr/bin/env python3
import argparse,pathlib,subprocess,json,hashlib,random,statistics
p=argparse.ArgumentParser()
for k in ('a','a2','b','db','out'):p.add_argument('--'+k,required=True)
p.add_argument('--samples',type=int,default=5);a=p.parse_args()
out=pathlib.Path(a.out);out.mkdir(exist_ok=True)
arms={k:getattr(a,k.lower()) for k in ('A','A2','B')}
def sha(path):
 with open(path,'rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
(out/'binaries.json').write_text(json.dumps({k:sha(v) for k,v in arms.items()},indent=2))
def run(arm,mode,audit=False):return json.loads(subprocess.check_output([arms[arm],mode,a.db,*(['audit'] if audit else [])],text=True))
rng=random.Random(722);results=[]
with (out/'raw.jsonl').open('w',buffering=1) as f:
 # Unverified baseline and candidate must produce identical complete rows,
 # as must verified baseline/candidate. Complete ordered row digests and stats/page parity.
 audited={}
 for mode in ('unverified','verified'):
  for arm in arms:
   r=run(arm,mode,True);f.write(json.dumps(dict(arm=arm,mode=mode,audit_run=True,**r))+'\n')
   audited[arm,mode]=[(z['signature'],z['audit']) for z in r['data']['rows']]
 assert all(x==audited['A','unverified'] for x in audited.values()),'full opening row parity'
 samples={k:[] for k in arms}
 for block in range(a.samples):
  order=list(arms);rng.shuffle(order)
  for arm in order:
   r=run(arm,'verified')
   assert [z['signature'] for z in r['data']['rows']]==[x[0] for x in audited[arm,'verified']]
   samples[arm].append(r);f.write(json.dumps(dict(arm=arm,mode='verified',block=block,**r))+'\n')
 def ci(x,y):
  ratios=[b/a for a,b in zip(x,y)]
  boot=sorted(statistics.median(rng.choices(ratios,k=len(ratios))) for _ in range(2000))
  return [boot[50],boot[1949]]
 for i,case in enumerate(('root','e4','sicilian','rated')):
  res={'case':case,'count':audited['A','verified'][i][0][0],'metrics':{}}
  for metric in ('prepare_ns','reuse_ns','ordinary_ns'):
   times={k:[r['data']['rows'][i][metric]/1e6 for r in v] for k,v in samples.items()}
   res['metrics'][metric]={'median_ms':{k:statistics.median(v) for k,v in times.items()},'B_A_ci':ci(times['A'],times['B']),'A2_A_ci':ci(times['A'],times['A2'])}
  res['retained_bytes']={k:samples[k][0]['data']['rows'][i]['retained_bytes'] for k in arms}
  results.append(res);print(json.dumps(res),flush=True)
 receipt={'verify_median_ms':{k:statistics.median(r['data']['verify_ns']/1e6 for r in v) for k,v in samples.items()},'pin_wall_median_ms':{k:statistics.median(r['pin_wall_ns']/1e6 for r in v) for k,v in samples.items()},'results':results}
 (out/'summary.json').write_text(json.dumps(receipt,indent=2));print(json.dumps(receipt),flush=True)
