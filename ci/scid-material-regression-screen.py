#!/usr/bin/env python3
import argparse,pathlib,json,subprocess,statistics,random,hashlib
p=argparse.ArgumentParser()
for k in ('a','a2','b','r','root','out'):p.add_argument('--'+k,required=True)
p.add_argument('--samples',type=int,required=True)
a=p.parse_args();root=pathlib.Path(a.root);out=pathlib.Path(a.out);out.mkdir(exist_ok=True)
arms={k:getattr(a,k.lower()) for k in ('A','A2','B','R')}
rng=random.Random(143);results=[]
def sha(path):
    with open(path,'rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
(out/'binaries.json').write_text(json.dumps({k:sha(v) for k,v in arms.items()},indent=2))
def run(arm,mode,path,case,audit=False):return json.loads(subprocess.check_output([arms[arm],mode,str(path),case,*(['audit'] if audit else [])],text=True))
def ci(x,y):
    ratios=[b/a for a,b in zip(x,y)]
    boot=sorted(statistics.median(rng.choices(ratios,k=len(ratios))) for _ in range(2000))
    return [boot[50],boot[1949]]
with (out/'raw.jsonl').open('w',buffering=1) as log:
    for mode,name in [('scid','corpus.si5'),('scid-certified','corpus.si5')]:
        path=root/name
        for case in ('material','root','e4','boolean','fragment','mirror'):
            audited={}
            for arm in arms:
                r=run(arm,mode,path,case,True);audited[arm]=[r['signature'],r.get('audit')]
                log.write(json.dumps(dict(arm=arm,mode=mode,case=case,audit_run=True,**r))+'\n')
            assert audited['A']==audited['A2']==audited['B']==audited['R'],(mode,case,audited)
            samples={k:[] for k in arms}
            for block in range(a.samples):
                order=list(arms);rng.shuffle(order)
                for arm in order:
                    r=run(arm,mode,path,case)
                    assert r['signature']==audited[arm][0],(mode,case,arm)
                    samples[arm].append(r['elapsed_ns']/1e6)
                    log.write(json.dumps(dict(arm=arm,mode=mode,case=case,block=block,**r))+'\n')
            result=dict(mode=mode,case=case,signature=audited['A'][0],median_ms={k:statistics.median(v) for k,v in samples.items()},A2_A_ci=ci(samples['A'],samples['A2']),B_A_ci=ci(samples['A'],samples['B']),R_A_ci=ci(samples['A'],samples['R']),R_B_ci=ci(samples['B'],samples['R']))
            results.append(result);print(json.dumps(result),flush=True)
            (out/'summary.json').write_text(json.dumps(results,indent=2))
