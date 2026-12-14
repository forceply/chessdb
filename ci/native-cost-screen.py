#!/usr/bin/env python3
"""Work and allocations only; instrumentation perturbs elapsed time."""
import argparse,hashlib,json,pathlib,subprocess,statistics
p=argparse.ArgumentParser()
for k in ('a','b','fixtures','manifest','tier','out'):p.add_argument('--'+k,required=True)
a=p.parse_args();out=pathlib.Path(a.out);out.mkdir(exist_ok=True)
m=json.load(open(a.manifest))['tiers'][a.tier]
arms={'A':a.a,'B':a.b}
def run(arm,db,case):return json.loads(subprocess.check_output([arms[arm],str(db),case],text=True))
results=[]
with (out/'cost-raw.jsonl').open('w',buffering=1) as f:
 for ext in ('cbh','2cbh'):
  db=pathlib.Path(a.fixtures)/(m['stem']+'.'+ext)
  for case in ('root','opening','late','boolean','window','metadata','material','fragment','combined','mirror','variation','annotation'):
   rows={k:[] for k in arms}
   for rep in range(3):
    for arm in arms:
     r=run(arm,db,case);r.pop('elapsed_ns');r.pop('compile_ns')
     rows[arm].append(r);f.write(json.dumps(dict(arm=arm,format=ext,case=case,rep=rep,**r))+'\n')
   assert len({(r['matches'],r['digest']) for v in rows.values() for r in v})==1,(ext,case)
   # Both arrays are [allocation/reallocation calls, total requested bytes],
   # or [entered starts, successfully applied moves] for callback counts.
   summary={arm:{key:[statistics.median(r[key][i] for r in rr) for i in range(2)] for key in ('compile_alloc','query_alloc','callbacks')} for arm,rr in rows.items()}
   summary.update(format=ext,case=case,signature=[rows['A'][0]['matches'],rows['A'][0]['digest']],annotation={arm:[rr[0]['annotation_payload_records'],rr[0]['annotation_topology_records']] for arm,rr in rows.items()})
   results.append(summary);print(json.dumps(summary),flush=True);(out/'cost-summary.json').write_text(json.dumps(results,indent=2))
