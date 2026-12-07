import hashlib,json,pathlib,random,statistics,subprocess,sys,time
from collections import defaultdict
from pathlib import Path
p=Path.cwd()
arms={'A':'baseline','A2':'baseline','B':'ranked-split'}
if len(sys.argv)>1: arms['C']=sys.argv[1]
if len(sys.argv)>2: arms['D']=sys.argv[2]
rng=random.Random(72181)
cases=[('e4','rows'),('e4','counted'),('e4','next'),('or-control','counted'),('not-control','rows')]
def run(arm,case,view):
    return json.loads(subprocess.check_output(['taskset','-c','3',str(p/'bins'/arms[arm]),'bench',str(p/'fixture.pb'),'100000',case,view,'optimized'],text=True))
def sha(path):
    with open(path,'rb') as f:return hashlib.file_digest(f,'sha256').hexdigest()
before=sha('fixture.pb')
out={'arms':arms,'binaries':{a:sha(p/'bins'/v) for a,v in arms.items()},'fixture_sha256':before,'affinity':3,'cells':[]}
filename='repeat-'+str(len(arms))+'-arms.json'
for case,view in cases:
    samples=defaultdict(list)
    expected=run('A',case,view)['identity']
    for arm in arms:assert run(arm,case,view)['identity']==expected
    for i in range(30):
        order=list(arms);rng.shuffle(order)
        for arm in order:
            v=run(arm,case,view);assert v['identity']==expected
            samples[arm].append(v)
    a=[v['ns'] for v in samples['A']]
    stats={}
    for arm, vals in samples.items():
        b=[v['ns'] for v in vals]
        ratios=[y/x for x,y in zip(a,b)]
        control=sorted(statistics.median(rng.choices(ratios,k=len(ratios))) for _ in range(3000))
        stats[arm]={'median_ms':statistics.median(b)/1e6,'ratio':statistics.median(ratios),'ci95':[control[75],control[2925]]}
    out['cells'].append({'case':case,'view':view,'stats':stats,'samples':samples})
    Path(filename).write_text(json.dumps(out,indent=2))
    print(case,view,stats,flush=True)
assert sha('fixture.pb')==before
out['complete']=True
Path(filename).write_text(json.dumps(out,indent=2))
