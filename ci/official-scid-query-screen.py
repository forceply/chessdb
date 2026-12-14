#!/usr/bin/env python3
import argparse,pathlib,json,subprocess,statistics,random,hashlib
p=argparse.ArgumentParser()
for k in ('a','a2','b','official','root','out'):p.add_argument('--'+k,required=True)
p.add_argument('--samples',type=int,default=15)
a=p.parse_args();root=pathlib.Path(a.root);out=pathlib.Path(a.out);out.mkdir(exist_ok=True)
rng=random.Random(673)
def sha(path):
 with open(path,'rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
bins={'A':a.a,'A2':a.a2,'B':a.b,'S':a.official}
(out/'binaries.json').write_text(json.dumps({k:sha(v) for k,v in bins.items()},indent=2))
def run(k,mode,case):
 if k=='S':args=[a.official,case,'SCID5',str(root/'corpus.si5')]
 else:args=[bins[k],mode,str(root/('compact.pb' if mode=='compact' else 'reference.pb' if mode=='reference' else 'corpus.si5')),case]
 return json.loads(subprocess.check_output(args,text=True))
def ci(x,y):
 ratios=[b/a for a,b in zip(x,y)]
 boot=sorted(statistics.median(rng.choices(ratios,k=len(ratios))) for _ in range(2000))
 return [boot[50],boot[1949]]
results=[]
with (out/'raw.jsonl').open('w',buffering=1) as f:
 for case in ('all','root','e4','sicilian'):
  modes=('scid','scid-certified','compact','reference')
  items=[(k,m) for m in modes for k in ('A','A2','B')]+[('S','official')]
  samples={k+'-'+m:[] for k,m in items}
  audit={}
  for k,m in items:
   r=run(k,m,case);audit[k+'-'+m]=r['signature'];f.write(json.dumps(dict(arm=k,mode=m,case=case,audit_run=True,**r))+'\n')
  for m in modes:assert audit['A-'+m]==audit['A2-'+m]==audit['B-'+m],(case,m,audit)
  # Admission is result parity, never force equivalence by discarding differing IDs.
  admitted={m:audit['B-'+m]==audit['S-official'] for m in modes}
  for block in range(a.samples):
   order=list(items);rng.shuffle(order)
   for k,m in order:
    key=k+'-'+m;r=run(k,m,case);assert r['signature']==audit[key],(case,key,r)
    samples[key].append(r['elapsed_ns']/1e6);f.write(json.dumps(dict(arm=k,mode=m,case=case,block=block,**r))+'\n')
  for m in modes:
   res={'case':case,'mode':m,'admitted':admitted[m],'official_signature':audit['S-official'],'driver_signature':audit['B-'+m],'median_ms':{k:statistics.median(samples[k+'-'+m]) for k in ('A','A2','B')},'official_ms':statistics.median(samples['S-official']),'B_A_ci':ci(samples['A-'+m],samples['B-'+m]),'A2_A_ci':ci(samples['A-'+m],samples['A2-'+m])}
   if admitted[m]:res['B_official_ci']=ci(samples['S-official'],samples['B-'+m])
   results.append(res);print(json.dumps(res),flush=True)
  (out/'summary.json').write_text(json.dumps(results,indent=2))
