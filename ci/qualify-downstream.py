#!/usr/bin/env python3
"""Qualify this exact common checkout in the real canonical native backends.

Only disposable CI checkouts are modified. Normal source and manifests stay
untouched; no publishing or compatibility adapters. The paired fixture
exercises native and imported annotation truth, coverage and attachments.
"""
import argparse
import json
import pathlib
import re
import subprocess
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[1]
PINS = json.loads((ROOT / "ci/downstream-pins.json").read_text())
COMMON_VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text())["package"]["version"]

def run(*args, **kwargs):
    subprocess.run([str(a) for a in args], check=True, **kwargs)

def checkout(name, scratch):
    dst = scratch / name
    dst.mkdir()
    run("git", "init", "-q", dst)
    run("git", "-C", dst, "fetch", "--depth=1", "https://github.com/" + ("forceply/" if name == "plybyte" else "itshak/") + name + ".git", PINS[name])
    run("git", "-C", dst, "checkout", "--detach", "FETCH_HEAD")
    assert subprocess.check_output(["git", "-C", str(dst), "rev-parse", "HEAD"], text=True).strip() == PINS[name]
    return dst

def patch_manifest(path, cb, registry):
    text = path.read_text()
    start = text.index("[patch.crates-io]")
    before = text[:start]
    after = text[start:].splitlines()[1:]
    # Only change the coordinated overrides; preserve unrelated sections.
    assert all(not line.strip() or line.strip().startswith("#") or "=" in line for line in after)
    assert not any(line.strip().startswith("[") for line in after)
    overrides = {"chessdb": ROOT}
    for name in ("cbvault","cbvault-format","cbvault-chess","cbvault-fixtures"):
        overrides[name] = cb/"crates"/name
    if not registry:
        before += "[patch.crates-io]\n"
        before += 'gigachess = { git = "https://github.com/itshak/gigachess-rs.git", rev = "'+PINS["gigachess_revision"]+'" }\n'
    else:
        before += "[patch.crates-io]\n"
    before += "".join(n+" = { path = "+json.dumps(str(p))+" }\n" for n,p in overrides.items())
    path.write_text(before)
    tomllib.loads(before)

def resolve(manifest, registry):
    run("cargo", "update", "--workspace", "--manifest-path", manifest)
    meta = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--all-features", "--format-version", "1", "--manifest-path", str(manifest)]))
    common = [p for p in meta["packages"] if p["name"] == "chessdb"]
    assert len(common) == 1 and common[0]["version"] == COMMON_VERSION, common
    assert pathlib.Path(common[0]["manifest_path"]).resolve() == ROOT/"Cargo.toml"
    assert not any(p["name"] == "chessdb-core-poc" for p in meta["packages"])
    gc = [p for p in meta["packages"] if p["name"]=="gigachess"]
    assert len(gc)==1 and gc[0]["version"]==PINS["gigachess"],gc
    if registry:
        assert gc[0]["source"]=="registry+https://github.com/rust-lang/crates.io-index"
    else:
        assert gc[0]["source"].endswith("#"+PINS["gigachess_revision"])
    return common[0]["id"], gc[0]["id"]

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("scratch", type=pathlib.Path)
    p.add_argument("--registry-gigachess", action="store_true",
                   help="Require the published upstream identity (mandatory for release).")
    a = p.parse_args()
    scratch = a.scratch.resolve()
    scratch.mkdir(parents=True, exist_ok=False)
    cb = checkout("cbvault", scratch)
    pb = checkout("plybyte", scratch)
    # The existing CBVault direct Git dependency must resolve the exact
    # current common checkout, not the older common candidate.
    m = cb/"crates/cbvault/Cargo.toml"
    s = m.read_text()
    s,n = re.subn(r'(?m)^chessdb = \{[^\n]+\}$',
                  lambda _: 'chessdb = { version = "0.2.0", path = '+json.dumps(str(ROOT))+' }',s)
    assert n==1
    m.write_text(s)
    tomllib.loads(s)
    if a.registry_gigachess:
        m=cb/"Cargo.toml"
        s=m.read_text()
        s,n=re.subn(r'(?m)^\[patch\.crates-io\]\n[^\n]*gigachess[^\n]*\n?', '', s)
        assert n==1
        m.write_text(s)
        tomllib.loads(s)
    manifest=pb/"research/canonical-api-consumer/Cargo.toml"
    for m in [pb/"Cargo.toml",manifest]:
        patch_manifest(m,cb,a.registry_gigachess)
    ids = {
        "cbvault": resolve(cb/"Cargo.toml",a.registry_gigachess),
        "plybyte": resolve(pb/"Cargo.toml",a.registry_gigachess),
        "paired": resolve(manifest,a.registry_gigachess),
    }
    assert len(set(ids.values())) == 1, ids
    run("cargo","test","--locked","--manifest-path",cb/"Cargo.toml","-p","cbvault",
        "--lib","--test","query_annotations_shared","--test","query_game_data","--test","query_position","--test","query_material_shared")
    run("cargo","test","--locked","--manifest-path",pb/"Cargo.toml","-p","plybyte",
        "--features","native,cbvault,research","--test","native_preview","--test","canonical_native")
    run("cargo","test","--locked","--manifest-path",manifest,"--test","annotation_pair")
    (scratch/"receipt.json").write_text(json.dumps({"passed":True,"pins":PINS,"common_and_gigachess_ids":ids,
        "registry_gigachess":a.registry_gigachess,"chessdb_revision":subprocess.check_output(["git","-C",str(ROOT),"rev-parse","HEAD"],text=True).strip()},indent=2)+"\n")

if __name__ == "__main__":
    main()
