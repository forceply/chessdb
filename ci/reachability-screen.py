#!/usr/bin/env python3
"""Run isolated A/A2/B binaries against the same generated corpus; screening only."""
import argparse, hashlib, json, random, statistics, subprocess, pathlib
p=argparse.ArgumentParser()
p.add_argument("--a",required=True)
p.add_argument("--a2",required=True)
p.add_argument("--b",required=True)
p.add_argument("--g",required=True)
p.add_argument("--r",required=True)
p.add_argument("--out",required=True)
p.add_argument("--records",type=int,default=25000)
p.add_argument("--samples",type=int,default=30)
a=p.parse_args()
out=pathlib.Path(a.out);out.mkdir(parents=True,exist_ok=True)
prefix=str(out/"corpus")
subprocess.run([a.a,"generate",prefix,str(a.records)],check=True)
binaries={"A":a.a,"A2":a.a2,"G":a.g,"R":a.r,"B":a.b}
sha=lambda path:hashlib.sha256(pathlib.Path(path).read_bytes()).hexdigest()
(out/"identities.json").write_text(json.dumps({"records":a.records,"samples":a.samples,"binaries":{k:sha(v) for k,v in binaries.items()},"corpora":{k:sha(prefix+"-"+k+".bin") for k in ("random","quiet")}},indent=2))
def run(binary,mode,case):
    return json.loads(subprocess.check_output([binary,mode,case,prefix],text=True))
def p95(values):
    return sorted(values)[min(len(values)-1, int(0.95*len(values)))]
def ci_ratio(x,y):
    rng=random.Random(37)
    ratios=[b/a for a,b in zip(x,y)]
    boot=sorted(statistics.median(rng.choices(ratios,k=len(ratios))) for _ in range(2000))
    return [boot[50],boot[1949]]
rng=random.Random(391)
results=[]
with (out/"raw.jsonl").open("w", buffering=1) as log:
    for case in ("root","opening","late","quiet","boolean","fragment_root","fragment_rare","fragment_mirror","fragment_dense"):
        oracle=run(a.a,"oracle",case)
        log.write(json.dumps({"arm":"oracle",**oracle})+"\n")
        for mode in (("generic",) if case == "boolean" else ("kernel","generic")):
            for binary in binaries.values():
                warm=run(binary,mode,case)
                assert (warm["matches"],warm["digest"])==(oracle["matches"],oracle["digest"]),warm
            by_arm={k:[] for k in binaries}
            for block in range(a.samples):
                arms=list(binaries);rng.shuffle(arms)
                for arm in arms:
                    row=run(binaries[arm],mode,case)
                    row.update(arm=arm,block=block)
                    log.write(json.dumps(row)+"\n")
                    assert (row["matches"],row["digest"])==(oracle["matches"],oracle["digest"]),row
                    by_arm[arm].append(row)
            times={k:[x["elapsed_ns"] for x in v] for k,v in by_arm.items()}
            result={"case":case,"mode":mode,"median_ms":{k:statistics.median(v)/1e6 for k,v in times.items()},"p95_ms":{k:p95(v)/1e6 for k,v in times.items()},"paired_A2_over_A_ci":ci_ratio(times["A"],times["A2"]),"paired_B_over_A_ci":ci_ratio(times["A"],times["B"]),"paired_G_over_A_ci":ci_ratio(times["A"],times["G"]),"paired_R_over_A_ci":ci_ratio(times["A"],times["R"]),"visited":{k:v[0]["visited"] for k,v in by_arm.items()},"matches":oracle["matches"],"digest":oracle["digest"]}
            results.append(result);print(json.dumps(result),flush=True)
            (out/"summary.json").write_text(json.dumps(results,indent=2))
