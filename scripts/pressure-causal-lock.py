#!/usr/bin/env python3
"""Research-only matched finite replay: separate foundation lock from runtime."""
import json, math, pathlib, random, statistics, subprocess, sys, tempfile, time
root, output = map(pathlib.Path, sys.argv[1:])
arms = ("published", "main", "original", "dispatch", "repeatMain")
rng = random.Random(20270102)
rows = []
exact_keys = ("records", "inputDigest", "matches", "witnesses", "observed", "digest")


def run(arm, case):
    path = root / ("main" if arm == "repeatMain" else arm)
    with tempfile.TemporaryDirectory() as d:
        receipt = pathlib.Path(d) / "time"
        start = time.perf_counter()
        v = json.loads(subprocess.check_output(
            ["/usr/bin/time", "-f", "%U %S %M", "-o", str(receipt), str(path), case, "1000"],
            timeout=90))
        v["wallProcessMs"] = (time.perf_counter() - start) * 1000
        user, system, rss = map(float, receipt.read_text().split())
        v.update(cpuMs=(user + system) * 1000, peakRssKiB=int(rss))
        assert v["records"] == 97000 and v["observed"] > 0 and v["ns"] > 0
        return v


def compare(raw, a, b):
    logs = [math.log(r["runs"][b]["ns"] / r["runs"][a]["ns"]) for r in raw]
    boot = sorted(math.exp(statistics.mean(rng.choices(logs, k=len(logs)))) for _ in range(5000))
    def med(arm, field):
        return statistics.median(r["runs"][arm][field] for r in raw)
    return dict(base=a, candidate=b, ratio=math.exp(statistics.mean(logs)),
                ci95=[boot[125], boot[4874]],
                medianNs=[med(a, "ns"), med(b, "ns")],
                observedMaxNs=[max(r["runs"][x]["ns"] for r in raw) for x in (a, b)],
                medianAllocations=[med(a, "allocationCalls"), med(b, "allocationCalls")],
                medianBytes=[med(a, "requestedBytes"), med(b, "requestedBytes")],
                medianCpuMs=[med(a, "cpuMs"), med(b, "cpuMs")],
                medianRssKiB=[med(a, "peakRssKiB"), med(b, "peakRssKiB")])


for case in ("specialized", "generic", "branches"):
    warmup = {arm: run(arm, case) for arm in arms}
    keys = lambda v: tuple(v[k] for k in exact_keys)
    assert len({keys(v) for v in warmup.values()}) == 1
    expected = keys(warmup["main"])
    raw = []
    for i in range(10):
        offset = i % len(arms)
        order = arms[offset:] + arms[:offset]
        if i >= len(arms):
            order = tuple(reversed(order))
        runs = {arm: run(arm, case) for arm in order}
        assert all(keys(v) == expected for v in runs.values()), (case, i)
        raw.append(dict(order=order, runs=runs))
    comparisons = [compare(raw, a, b) for a, b in (
        ("published", "main"), ("main", "original"), ("main", "dispatch"),
        ("original", "dispatch"), ("main", "repeatMain"))]
    rows.append(dict(case=case, raw=raw, comparisons=comparisons))
    output.write_text(json.dumps(dict(scope="synthetic legal 97-record corpus; 97000 repeated records per sample; no storage", cases=rows), indent=2) + "\n")
