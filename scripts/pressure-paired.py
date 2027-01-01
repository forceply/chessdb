#!/usr/bin/env python3
"""Bounded synthetic native executor guard, not a database throughput claim."""
import argparse,json,math,pathlib,random,statistics,subprocess,tempfile,time
p=argparse.ArgumentParser()
for x in ("base","candidate","whole","output"):
    p.add_argument("--"+x,type=pathlib.Path,required=True)
a=p.parse_args()
rng=random.Random(20270101)
rows=[]
def run(path,case):
    with tempfile.TemporaryDirectory() as d:
        f=pathlib.Path(d)/"time"
        start=time.perf_counter()
        v=json.loads(subprocess.check_output(
            ["/usr/bin/time","-f","%U %S %M","-o",str(f),str(path),case,"1000"],timeout=90))
        v["wallProcessMs"]=(time.perf_counter()-start)*1000
        user,system,rss=map(float,f.read_text().split())
        v.update(cpuMs=(user+system)*1000,peakRssKiB=int(rss))
        assert v["records"]==97000 and v["observed"]>0 and v["ns"]>0
        return v
def exact(v):return tuple(v[k] for k in ("records","inputDigest","matches","witnesses","observed","digest"))
for case in ("specialized","generic","branches"):
    raw=[]
    for i in range(-1,9):
        order=("old","new","repeatBase") if i%3==0 else (("new","repeatBase","old") if i%3==1 else ("repeatBase","old","new"))
        r={name:run(a.candidate if name=="new" else a.base,case) for name in order}
        assert len({exact(x) for x in r.values()})==1,(case,r)
        if i>=0:raw.append({"order":order,"runs":r})
    comparisons=[]
    for arm in ("new","repeatBase"):
        logs=[math.log(x["runs"][arm]["ns"]/x["runs"]["old"]["ns"]) for x in raw]
        boot=sorted(math.exp(statistics.mean(rng.choices(logs,k=len(logs)))) for _ in range(5000))
        med=lambda k,field:statistics.median(x["runs"][k][field] for x in raw)
        comparisons.append(dict(arm=arm,coreRatio=math.exp(statistics.mean(logs)),ci95=[boot[125],boot[4874]],
            oldMedianNs=med("old","ns"),newMedianNs=med(arm,"ns"),oldObservedMaxNs=max(x["runs"]["old"]["ns"] for x in raw),
            newObservedMaxNs=max(x["runs"][arm]["ns"] for x in raw),oldMedianAlloc=med("old","allocationCalls"),
            newMedianAlloc=med(arm,"allocationCalls"),oldMedianBytes=med("old","requestedBytes"),newMedianBytes=med(arm,"requestedBytes")))
    rows.append(dict(case=case,raw=raw,comparisons=comparisons))
    a.output.write_text(json.dumps({"scope":"synthetic actual legal replay endpoints, no storage I/O","finite":rows},indent=2)+"\n")
whole=[]
for i in range(-1,7):
    order=("direct","battery") if i%2==0 else ("battery","direct")
    r={case:run(a.whole,case) for case in order}
    assert r["direct"]["inputDigest"]==r["battery"]["inputDigest"]
    assert r["battery"]["matches"]>r["direct"]["matches"]
    if i>=0:whole.append({"order":order,"runs":r})
for case in ("direct","battery"):
    assert len({exact(r["runs"][case]) for r in whole})==1
a.output.write_text(json.dumps({"scope":"synthetic actual legal replay endpoints, no storage I/O",
                               "finite":rows,"newWholeRecord":whole},indent=2)+"\n")
