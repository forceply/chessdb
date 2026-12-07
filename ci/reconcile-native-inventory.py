#!/usr/bin/env python3
"""Reconcile proposal functions with compiler evidence at exact pinned source.

A matching path on changed source is deliberately not accepted. This is
reachability evidence, not an automatic API ownership decision.
"""
import argparse
import collections
import csv
import hashlib
import json
import subprocess
from pathlib import Path

ROOT = Path(__file__).resolve().parents[1]
CHANGE = ROOT / "openspec/changes/establish-universal-database-api"


def rows(path):
    with path.open(newline="") as f:
        yield from csv.DictReader(f, delimiter="\t")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--artifacts", type=Path, required=True)
    parser.add_argument("--cbvault", type=Path, required=True)
    parser.add_argument("--plybyte", type=Path, required=True)
    parser.add_argument("--output", type=Path, required=True)
    args = parser.parse_args()
    pins = json.loads((ROOT / "ci/universal-api-baseline-pins.json").read_text())
    hashes = {(r["repository"], r["source_file"]): r["sha256"]
              for r in rows(CHANGE / "inventory-source-sha256.tsv")}
    functions = list(rows(CHANGE / "function-inventory.tsv"))
    counts = collections.Counter()
    result = []
    for repo, checkout in [("cbvault", args.cbvault), ("plybyte", args.plybyte)]:
        revision = pins[repo]["revision"]
        source_matches = {}
        for (r, source), expected in hashes.items():
            if r != repo:
                continue
            data = subprocess.run(
                ["git", "-C", str(checkout), "show", f"{revision}:{source}"],
                stdout=subprocess.PIPE, stderr=subprocess.DEVNULL, check=False)
            source_matches[source] = (
                "not-in-baseline" if data.returncode else
                "matched" if hashlib.sha256(data.stdout).hexdigest() == expected
                else "source-changed")
        evidence = collections.defaultdict(set)
        for package in pins[repo]["packages"]:
            profiles = args.artifacts / f"universal-baseline-{package}" / "profiles"
            receipt = json.loads((profiles / "receipt.json").read_text())
            assert receipt["revision"] == revision
            for profile in receipt["profiles"]:
                assert profile["exit"] == 0
                directory = profiles / profile["profile"]
                assert hashlib.sha256((directory / "raw.json").read_bytes()).hexdigest() == profile["raw_sha256"]
                for item in rows(directory / "items.tsv"):
                    if item["crate_id"] != "0" or item["kind"] != "function" or not item["start_line"]:
                        continue
                    evidence[(item["file"], item["path"].rsplit("::", 1)[-1])].add(
                        (int(item["start_line"]), int(item["end_line"]), item["path"], package + ":" + profile["profile"]))
        for row in functions:
            if row["repository"] != repo:
                continue
            source = row["source_file"]
            status = source_matches[source]
            hits = []
            if status == "matched":
                line = int(row["line"])
                hits = [e for e in evidence[(source, row["function"])] if e[0] <= line <= e[1]]
                status = "resolved" if hits else "not-resolved"
            counts[(repo, status)] += 1
            result.append(dict(row, compiler_paths=" | ".join(sorted({e[2] for e in hits})),
                               compiler_profiles=" | ".join(sorted({e[3] for e in hits})),
                               reachability=status))
    with args.output.open("w", newline="") as f:
        writer = csv.DictWriter(f, fieldnames=list(result[0]), delimiter="\t", lineterminator="\n")
        writer.writeheader()
        writer.writerows(result)
    for key, count in sorted(counts.items()):
        print(*key, count)
    print("Total", len(result))


if __name__ == "__main__":
    main()
