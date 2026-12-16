import argparse, pathlib, hashlib, json, random, subprocess, statistics
p=argparse.ArgumentParser()
for k in ('a','a2','b','tier','fixtures','manifest','out'): p.add_argument('--'+k,required=True)
a=p.parse_args();out=pathlib.Path(a.out);out.mkdir(exist_ok=True)
m=json.load(open(a.manifest))['tiers'][a.tier]
arms={k:getattr(a,k.lower()) for k in ('A','A2','B')}
rng=random.Random(741);results=[]
def run(arm,db,case,extra=()): return json.loads(subprocess.check_output([arms[arm],str(db),case,*extra],text=True))
with (out/'raw.jsonl').open('w',buffering=1) as f:
    for ext in ('cbh','2cbh'):
        db=pathlib.Path(a.fixtures)/(m['stem']+'.'+ext)
        for case in ('root','e4','sicilian','rated'):
            sig={}
            for arm in arms:
                path=out/f'{ext}-{case}-{arm}.rows'
                row=run(arm,db,case,[str(path)])
                with path.open('rb') as src: sig[arm]=(row['count'],hashlib.file_digest(src,'sha256').hexdigest())
                f.write(json.dumps(dict(arm=arm,case=case,format=ext,audit=True,signature=sig[arm],**row))+'\n')
                path.unlink()
            assert len(set(sig.values()))==1,(ext,case,sig)
            samples={k:[] for k in arms}
            for block in range(10 if a.tier!='standard' else 5):
                order=list(arms);rng.shuffle(order)
                for arm in order:
                    row=run(arm,db,case)
                    assert row['count']==sig[arm][0]
                    samples[arm].append(row)
                    f.write(json.dumps(dict(arm=arm,case=case,format=ext,block=block,**row))+'\n')
            result=dict(format=ext,case=case,signature=sig['A'],metrics={})
            for metric in ('prepare_ns','reuse_ns','ordinary_ns'):
                times={k:[r[metric]/1e6 for r in v] for k,v in samples.items()}
                def ci(x,y):
                    ratios=[b/a for a,b in zip(x,y)]
                    boot=sorted(statistics.median(rng.choices(ratios,k=len(ratios))) for _ in range(2000))
                    return [boot[50],boot[1949]]
                result['metrics'][metric]=dict(median_ms={k:statistics.median(v) for k,v in times.items()},A2_A_ci=ci(times['A'],times['A2']),B_A_ci=ci(times['A'],times['B']))
            results.append(result);print(json.dumps(result),flush=True)
            (out/'summary.json').write_text(json.dumps(results,indent=2))
