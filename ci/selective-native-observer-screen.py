#!/usr/bin/env python3
"""Actual same-physical-hybrid native observer contract and event isolation."""
import argparse,hashlib,json,pathlib,random,statistics,subprocess
p=argparse.ArgumentParser()
for k in ('a','a2','b','u','e','fixtures','out'):p.add_argument('--'+k,required=True)
p.add_argument('--samples',type=int,default=10);args=p.parse_args()
root=pathlib.Path(args.fixtures);out=pathlib.Path(args.out);out.mkdir(exist_ok=True)
arms={k:getattr(args,k.lower()) for k in ('A','A2','B','U','E')}
def sha(path):
    with open(path,'rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
(out/'identities.json').write_text(json.dumps({'binaries':{k:sha(v) for k,v in arms.items()},'hybrid':sha(root/'hybrid.pb')},indent=2))
rng=random.Random(804)
def run(k,audit=False):
    return json.loads(subprocess.check_output([arms[k],'measure',str(root/'hybrid.pb'),'hybrid-native',*(['audit'] if audit else []),'replay'],text=True))
def sig(r,audit=False):
    return [r['selection'],[(v['case'],v['signature'],v['next'] if audit else None) for v in r['rows']]]
def ci(x,y):
    ratios=[b/a for a,b in zip(x,y)]
    boot=sorted(statistics.median(rng.choices(ratios,k=len(ratios))) for _ in range(2000))
    return [boot[50],boot[1949]]
samples={k:[] for k in arms}
with (out/'raw.jsonl').open('w',buffering=1) as f:
    expected=None
    for k in arms:
        row=run(k,True);f.write(json.dumps(dict(arm=k,audit_run=True,**row))+'\n')
        if expected is None:expected=sig(row,True)
        assert sig(row,True)==expected,(k,'canonical and resumed parity')
        if k=='E':
            for v in row['rows']:
                if v['case'] in ('material','fragment-material'):
                    assert v['event_records']>0,(v,'no actual event consumer')
                else:assert v['event_records']==0,(v,'unexpected event admission')
    for block in range(args.samples):
        order=list(arms);rng.shuffle(order)
        for k in order:
            row=run(k);f.write(json.dumps(dict(arm=k,block=block,**row))+'\n')
            assert sig(row)==[expected[0],[(v[0],v[1],None) for v in expected[1]]]
            samples[k].append(row)
    results=[]
    for i,v in enumerate(expected[1]):
        times={k:[r['rows'][i]['elapsed_ns']/1e6 for r in rows] for k,rows in samples.items()}
        res={'case':v[0],'signature':v[1],'median_ms':{k:statistics.median(t) for k,t in times.items()},
             'A2_A_ci':ci(times['A'],times['A2']),'B_A_ci':ci(times['A'],times['B']),
             'U_B_ci':ci(times['B'],times['U']),'E_U_ci':ci(times['U'],times['E']),
             'E_B_ci':ci(times['B'],times['E']),
             'event_records':samples['E'][0]['rows'][i].get('event_records',0)}
        results.append(res);print(json.dumps(res),flush=True)
    (out/'summary.json').write_text(json.dumps(results,indent=2)+'\n')
