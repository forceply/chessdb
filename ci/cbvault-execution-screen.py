#!/usr/bin/env python3
"""Paired native-driver screen, exact ordered-ID and sampled witness parity."""
import argparse, hashlib, json, pathlib, random, statistics, subprocess
p=argparse.ArgumentParser()
for flag in ('a','a2','b','fixtures','manifest','tier','out'): p.add_argument('--'+flag,required=True)
p.add_argument('--samples',type=int,required=True)
a=p.parse_args()
m=json.load(open(a.manifest))['tiers'][a.tier]
out=pathlib.Path(a.out);out.mkdir(parents=True,exist_ok=True)
binaries={k:getattr(a,k.lower()) for k in ('A','A2','B')}
def digest(path):
    with open(path,'rb') as f: return hashlib.file_digest(f,'sha256').hexdigest()
def run(arm,db,case,extra=()):
    return json.loads(subprocess.check_output([binaries[arm],str(db),case,*extra],text=True))
rng=random.Random(771)
cases=('root','opening','late','boolean','window','metadata','material','fragment','combined','mirror','variation','annotation')
if a.tier=='standard': cases=('root','opening','late','boolean','window','metadata','material','fragment','combined','mirror','variation','annotation')
results=[]
(out/'identities.json').write_text(json.dumps({'tier':a.tier,'archive_sha256':m['sha256'],'games':m['games'],'samples':a.samples,'binaries':{k:digest(v) for k,v in binaries.items()}},indent=2))
with (out/'raw.jsonl').open('w',buffering=1) as log:
    for ext in ('cbh','2cbh'):
        db=pathlib.Path(a.fixtures)/(m['stem']+'.'+ext)
        for case in cases:
            signatures={}
            for arm in binaries:
                path=str(out/f'{ext}-{case}-{arm}.ids')
                row=run(arm,db,case,[path])
                signatures[arm]=(row['matches'],row['digest'],digest(path),digest(path+'.witnesses'))
                log.write(json.dumps(dict(arm=arm,format=ext,case=case,audit=True,signature=signatures[arm],**row))+'\n')
                pathlib.Path(path).unlink();pathlib.Path(path+'.witnesses').unlink()
            assert len(set(signatures.values()))==1,(ext,case,signatures)
            by_arm={k:[] for k in binaries}
            for rep in range(a.samples):
                order=list(binaries);rng.shuffle(order)
                for arm in order:
                    row=run(arm,db,case)
                    assert (row['matches'],row['digest'])==signatures[arm][:2]
                    log.write(json.dumps(dict(arm=arm,format=ext,case=case,block=rep,**row))+'\n')
                    by_arm[arm].append(row)
            times={k:[r['elapsed_ns']/1e6 for r in v] for k,v in by_arm.items()}
            def ci(x,y):
                ratios=[b/a for a,b in zip(x,y)]
                boot=sorted(statistics.median(rng.choices(ratios,k=len(ratios))) for _ in range(2000))
                return [boot[50],boot[1949]]
            result=dict(format=ext,case=case,signature=signatures['A'],median_ms={k:statistics.median(v) for k,v in times.items()},p95_ms={k:sorted(v)[min(len(v)-1,int(.95*len(v)))] for k,v in times.items()},paired_A2_over_A_ci=ci(times['A'],times['A2']),paired_B_over_A_ci=ci(times['A'],times['B']),diagnostics={k:{x:r[x] for x in ('eligible_headers','header_accepted','header_rejected','summary_decided','replayed_records')} for k,rows in by_arm.items() for r in rows[:1]},compile_median_ns={k:statistics.median(r['compile_ns'] for r in v) for k,v in by_arm.items()})
            results.append(result);print(json.dumps(result),flush=True)
            (out/'summary.json').write_text(json.dumps(results,indent=2))
