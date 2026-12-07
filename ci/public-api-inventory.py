#!/usr/bin/env python3
"""Capture compiler-resolved API evidence; not an automated ownership decision.

Rustdoc JSON is versioned, unstable tooling output, not a public ChessDB ABI.
Keep the raw JSON together with the normalized rows and exact toolchain.
"""
import argparse
import csv
import hashlib
import json
import os
from pathlib import Path
import subprocess
from itertools import combinations


def run(*args, **kwargs):
    return subprocess.check_output([str(a) for a in args], text=True, **kwargs)


def inventory(data):
    index = data["index"]
    paths = data["paths"]
    rows = []
    seen = set()

    def get(i):
        return index.get(str(i))

    def path(i):
        return "::".join(paths.get(str(i), {}).get("path", []))

    def walk(i, name, parent="", role="item", ancestors=frozenset()):
        item = get(i)
        if item is None or (str(i), name, role) in seen:
            return
        seen.add((str(i), name, role))
        kind, body = next(iter(item["inner"].items()))
        span = item["span"] or {}
        begin = span.get("begin", [None, None])
        end = span.get("end", [None, None])
        target = ""
        if kind == "use":
            target = path(body.get("id")) or body["source"]
        elif kind == "impl" and body.get("trait"):
            target = path(body["trait"]["id"]) or body["trait"]["path"]
        rows.append({
            "path": name, "parent": parent, "role": role, "kind": kind,
            "item_id": str(i), "crate_id": item["crate_id"],
            "visibility": json.dumps(item["visibility"], sort_keys=True),
            "file": span.get("filename", ""), "start_line": begin[0],
            "start_column": begin[1], "end_line": end[0], "end_column": end[1],
            "target": target, "attributes": item["attrs"],
            "compiler_item": item["inner"],
        })
        if str(i) in ancestors:
            return
        ancestors = ancestors | {str(i)}

        def children(ids, member_role, implicit=False, prefix=None):
            for n, j in enumerate(ids):
                member = get(j)
                if member is None:
                    continue
                if not implicit and member["visibility"] != "public":
                    continue
                member_name = member["name"]
                if member_name is None and "use" in member["inner"]:
                    member_name = member["inner"]["use"]["name"]
                if member_name is None:
                    member_name = str(n)
                base = name if prefix is None else prefix
                walk(j, base + "::" + member_name, base, member_role, ancestors)

        if kind == "module":
            children(body["items"], "export")
        elif kind == "use":
            j = body.get("id")
            target_item = get(j)
            if target_item and target_item["crate_id"] == 0 and str(j) not in ancestors:
                target_kind, target_body = next(iter(target_item["inner"].items()))
                if body["is_glob"] and target_kind == "module":
                    children(target_body["items"], "glob_export", prefix=parent)
                else:
                    walk(j, name, parent, "reexport_target", ancestors)
        elif kind in ("struct", "union", "enum", "variant"):
            if kind in ("struct", "variant"):
                shape = body["kind"]
                if isinstance(shape, dict):
                    if "tuple" in shape:
                        children(shape["tuple"], "field", implicit=(kind == "variant"))
                    for field_kind in ("plain", "struct"):
                        if field_kind in shape:
                            children(shape[field_kind]["fields"], "field", implicit=(kind == "variant"))
            elif kind == "union":
                children(body["fields"], "field")
            else:
                children(body["variants"], "variant", implicit=True)
            for j in body.get("impls", []):
                impl = get(j)
                if impl is None:
                    continue
                inner = impl["inner"]["impl"]
                trait = inner.get("trait")
                label = path(trait["id"]) or trait["path"] if trait else "inherent"
                walk(j, name + "::<" + label + ">#" + str(j), name, "impl", ancestors)
        elif kind == "trait":
            children(body["items"], "trait_item", implicit=True)
            for j in body.get("implementations", []):
                impl = get(j)
                if impl and impl["crate_id"] == 0:
                    walk(j, name + "::<implementation>#" + str(j), name, "trait_impl", ancestors)
        elif kind == "impl":
            children(body["items"], "impl_item", implicit=body.get("trait") is not None)

    root = get(data["root"])
    walk(data["root"], root["name"], role="crate")
    return sorted(rows, key=lambda r: (r["path"], r["role"], r["item_id"]))


def write_inventory(raw, out):
    data = json.loads(raw.read_text())
    if data["includes_private"]:
        raise ValueError("private rustdoc inventory must not be represented as public reachability")
    rows = inventory(data)
    out.mkdir(parents=True, exist_ok=True)
    with (out / "items.jsonl").open("w") as stream:
        for row in rows:
            stream.write(json.dumps(row, sort_keys=True) + "\n")
    fields = [k for k in rows[0] if k not in ("compiler_item", "attributes")]
    with (out / "items.tsv").open("w", newline="") as stream:
        writer = csv.DictWriter(stream, fieldnames=fields, delimiter="\t", extrasaction="ignore")
        writer.writeheader()
        writer.writerows(rows)
    (out / "raw.json").write_bytes(raw.read_bytes())
    counts = {}
    for row in rows:
        counts[row["kind"]] = counts.get(row["kind"], 0) + 1
    receipt = {"rustdoc_format_version": data["format_version"], "rows": len(rows),
               "kinds": counts, "raw_sha256": hashlib.sha256(raw.read_bytes()).hexdigest(),
               "unique_item_ids": len({r["item_id"] for r in rows}),
               "source_items": len({r["item_id"] for r in rows if r["file"] and r["crate_id"] == 0})}
    (out / "inventory.json").write_text(json.dumps(receipt, indent=2) + "\n")
    return receipt


def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("--raw", type=Path)
    p.add_argument("--manifest", type=Path)
    p.add_argument("--package")
    p.add_argument("--output", type=Path, required=True)
    p.add_argument("--target-dir", type=Path)
    p.add_argument("--powerset", action="store_true", help="compile every explicit feature subset")
    a = p.parse_args()
    if a.raw:
        print(json.dumps(write_inventory(a.raw, a.output)))
        return
    if not a.manifest or not a.package or not a.target_dir:
        p.error("provide --raw or --manifest, --package and --target-dir")
    manifest = a.manifest.resolve()
    target = a.target_dir.resolve()
    out = a.output.resolve()
    out.mkdir(parents=True, exist_ok=True)
    metadata = json.loads(run("cargo", "metadata", "--locked", "--no-deps",
                              "--format-version", "1", "--manifest-path", manifest))
    package = next(x for x in metadata["packages"] if x["name"] == a.package)
    lib = next(t for t in package["targets"] if "lib" in t["kind"])
    features = sorted(set(package["features"]) - {"default"})
    modes = [("default", []), ("no-default", ["--no-default-features"]),
             ("all", ["--all-features"])]
    sizes = range(1, len(features) + 1) if a.powerset else [1]
    for n in sizes:
        for subset in combinations(features, n):
            modes.append(("features-" + "+".join(subset),
                          ["--no-default-features", "--features", ",".join(subset)]))
    root = Path(metadata["workspace_root"])
    lock = root / "Cargo.lock"
    identity = {"package": package["name"], "version": package["version"],
                "revision": run("git", "-C", root, "rev-parse", "HEAD").strip(),
                "lock_sha256": hashlib.sha256(lock.read_bytes()).hexdigest(),
                "rustc": run("rustc", "-vV"), "cargo": run("cargo", "-V").strip(),
                "profiles": []}
    env = dict(os.environ, RUSTC_BOOTSTRAP="1")
    for name, flags in modes:
        raw = target / "doc" / (lib["name"].replace("-", "_") + ".json")
        raw.unlink(missing_ok=True)
        # Force rustdoc to regenerate: Cargo may otherwise consider a prior
        # profile's documentation fresh despite the shared output filename.
        cmd = ["cargo", "rustdoc", "--locked", "--manifest-path", str(manifest),
               "--package", a.package, "--lib", "--target-dir", str(target), *flags,
               "--", "-Z", "unstable-options", "--output-format", "json",
               "--document-hidden-items", "--cfg", "api_inventory_profile_" + hashlib.sha256(name.encode()).hexdigest()[:16]]
        proc = subprocess.run(cmd, env=env, text=True, stdout=subprocess.PIPE, stderr=subprocess.STDOUT)
        profile = out / name
        profile.mkdir(exist_ok=True)
        (profile / "rustdoc.log").write_text(proc.stdout)
        result = {"profile": name, "flags": flags, "exit": proc.returncode}
        if proc.returncode == 0 and raw.is_file():
            result.update(write_inventory(raw, profile))
        else:
            result["unresolved"] = True
        identity["profiles"].append(result)
        (out / "receipt.json").write_text(json.dumps(identity, indent=2) + "\n")
        print(json.dumps(result), flush=True)
    if any(x.get("unresolved") for x in identity["profiles"]):
        raise SystemExit("at least one feature profile did not produce an inventory")


if __name__ == "__main__":
    main()
