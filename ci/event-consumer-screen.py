#!/usr/bin/env python3
import argparse, pathlib, subprocess, json, random, statistics, hashlib
p=argparse.ArgumentParser()
for k in ('a','a2','b','out'):p.add_argument('--'+k,required=True)
p.add_argument('--samples',type=int,default=20);a=p.parse_args()
out=pathlib.Path(a.out);out.mkdir(exist_ok=True);prefix=str(out/'corpus')
subprocess.run([a.a,'generate',prefix,'25000'],check=True)
def sha(path):
 with open(path,'rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
(out/'identities.json').write_text(json.dumps({k:sha(v) for k,v in {'A':a.a,'A2':a.a2,'B':a.b,'random':prefix+'-random.bin','quiet':prefix+'-quiet.bin'}.items()},indent=2))
rng=random.Random(993);results=[]
def run(binary,mode,case):
 p=subprocess.run([binary,mode,case,prefix],check=True,capture_output=True,text=True)
 row=json.loads(p.stdout)
 if mode.startswith('event'):
  row['certification_ns']=int(p.stderr.strip().split('certification_ns=')[-1])
 if mode=='checked_event':
  row['fixture_conversion_ns']=int(p.stderr.strip().split('fixture_conversion_ns=')[-1])
 return row
def ci(x,y):
 ratios=[b/a for a,b in zip(x,y)]
 boot=sorted(statistics.median(rng.choices(ratios,k=len(ratios))) for _ in range(2000))
 return [boot[50],boot[1949]]
with (out/'raw.jsonl').open('w',buffering=1) as f:
 for case in ('root','opening','late','quiet','boolean','fragment_rare','fragment_mirror','fragment_dense','material','combined'):
  mode='generic' if case=='boolean' else 'kernel'
  arms={'A':(a.a,mode),'A2':(a.a2,mode),'R':(a.b,'event_ref'),'B':(a.b,'checked_event'),'W':(a.b,'event')}
  oracle=run(a.a,'oracle',case)
  sig=(oracle['matches'],oracle['digest'])
  rows={k:[] for k in arms}
  for block in range(a.samples):
   order=list(arms);rng.shuffle(order)
   for k in order:
    r=run(*arms[k],case);assert (r['matches'],r['digest'])==sig,(case,k,r,sig)
    rows[k].append(r);f.write(json.dumps(dict(arm=k,case=case,block=block,**{x:y for x,y in r.items() if x!='case'}))+'\n')
  t={k:[r['elapsed_ns']/1e6 for r in v] for k,v in rows.items()}
  cert={k:statistics.median(r['certification_ns']/1e6 for r in rows[k]) for k in ('R','W')}
  result=dict(case=case,signature=sig,median_ms={k:statistics.median(v) for k,v in t.items()},certification_median_ms=cert,visited={k:v[0]['visited'] for k,v in rows.items()},W_R_ci=ci(t['R'],t['W']),B_A_ci=ci(t['A'],t['B']),A2_A_ci=ci(t['A'],t['A2']))
  assert result['visited']['A']==result['visited']['B']==result['visited']['R']==result['visited']['W'],result
  results.append(result);print(json.dumps(result),flush=True);(out/'summary.json').write_text(json.dumps(results,indent=2))
