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
    run("git", "-C", dst, "fetch", "--depth=1", "https://github.com/" + ("forceply/" if name in ("plybyte", "scidvault") else "itshak/") + name + ".git", PINS[name])
    run("git", "-C", dst, "checkout", "--detach", "FETCH_HEAD")
    assert subprocess.check_output(["git", "-C", str(dst), "rev-parse", "HEAD"], text=True).strip() == PINS[name]
    return dst

def patch_manifest(path, cb=None):
    text = path.read_text()
    start = text.index("[patch.crates-io]")
    before = text[:start]
    after = text[start:].splitlines()[1:]
    assert all(not line.strip() or line.strip().startswith("#") or "=" in line for line in after)
    assert not any(line.strip().startswith("[") for line in after)
    overrides = {"chessdb": ROOT, "chessdb-exec": ROOT/"crates/chessdb-exec"}
    if cb is not None:
        for name in ("cbvault", "cbvault-format", "cbvault-chess"):
            overrides[name] = cb/"crates"/name
    # Registry GigaChess 0.4.1 is now published and used by all real candidates.
    # Preserve unrelated patch entries; never silently replace them.
    before += "[patch.crates-io]\n"
    for line in after:
        if "=" not in line or line.split("=", 1)[0].strip() not in {*overrides, "gigachess"}:
            before += line + "\n"
    before += "".join(n+" = { path = "+json.dumps(str(p))+" }\n" for n,p in overrides.items())
    tomllib.loads(before)
    path.write_text(before)

def patch_scid_manifest(path):
    # ScidVault still deliberately has a private driver. Test that real
    # implementation with its exact source and test suite; do not expose
    # a synthetic public adapter just to exercise a trait.
    text = path.read_text()
    source = tomllib.loads(text)["dependencies"]
    all_deps = {**source, **tomllib.loads(text).get("dev-dependencies", {})}
    for name, local in (("chessdb", ROOT), ("chessdb-exec", ROOT/"crates/chessdb-exec"),
                        ("chessdb-conformance", ROOT/"crates/chessdb-conformance")):
        if name not in all_deps and name=="chessdb-conformance":
            continue
        assert all_deps[name]["git"].endswith("/chessdb.git")
        text, count = re.subn(r"(?m)^"+re.escape(name)+r" = \{[^\n]+\}$",
                             lambda _: name+" = { path = "+json.dumps(str(local))+" }", text)
        assert count == 1, name
    tomllib.loads(text)
    path.write_text(text)

def resolve(manifest):
    run("cargo", "update", "--workspace", "--manifest-path", manifest)
    meta = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--all-features", "--format-version", "1", "--manifest-path", str(manifest)]))
    common = [p for p in meta["packages"] if p["name"] == "chessdb"]
    assert len(common) == 1 and common[0]["version"] == COMMON_VERSION, common
    assert pathlib.Path(common[0]["manifest_path"]).resolve() == ROOT/"Cargo.toml"
    assert not any(p["name"] == "chessdb-core-poc" for p in meta["packages"])
    execution = [p for p in meta["packages"] if p["name"] == "chessdb-exec"]
    assert len(execution) <= 1, execution
    if execution:
        assert execution[0]["version"] == COMMON_VERSION
        assert pathlib.Path(execution[0]["manifest_path"]).resolve() == ROOT/"crates/chessdb-exec/Cargo.toml"
    conformance = [p for p in meta["packages"] if p["name"]=="chessdb-conformance"]
    assert len(conformance)<=1,conformance
    if conformance:
        assert conformance[0]["version"]==COMMON_VERSION,conformance
        assert pathlib.Path(conformance[0]["manifest_path"]).resolve()==ROOT/"crates/chessdb-conformance/Cargo.toml"
    gc = [p for p in meta["packages"] if p["name"]=="gigachess"]
    assert len(gc)==1 and gc[0]["version"]==PINS["gigachess"],gc
    assert gc[0]["source"]=="registry+https://github.com/rust-lang/crates.io-index"
    return common[0]["id"], gc[0]["id"]

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("scratch", type=pathlib.Path)
    p.add_argument("--registry-gigachess", action="store_true",
                   help="Compatibility flag; published upstream identity is always required.")
    p.add_argument("--resolve-only", action="store_true", help="Check exact dependency identities without compiling.")
    a = p.parse_args()
    scratch = a.scratch.resolve()
    scratch.mkdir(parents=True, exist_ok=False)
    cb = checkout("cbvault", scratch)
    pb = checkout("plybyte", scratch)
    scid = checkout("scidvault", scratch)
    patch_scid_manifest(scid/"Cargo.toml")
    # Use the exact current common checkout and the coordinated native revisions.
    # Fixtures are private to the test workspace and must share the same source.
    patch_manifest(cb/"Cargo.toml")
    manifest=pb/"research/canonical-api-consumer/Cargo.toml"
    for m in [pb/"Cargo.toml",manifest]:
        patch_manifest(m,cb)
    s=manifest.read_text()
    s,n=re.subn(r'(?m)^cbvault-fixtures = \{[^\n]+\}$',
                lambda _: 'cbvault-fixtures = { path = '+json.dumps(str(cb/"crates/cbvault-fixtures"))+' }',s)
    assert n==1
    tomllib.loads(s)
    manifest.write_text(s)
    ids = {
        "cbvault": resolve(cb/"Cargo.toml"),
        "plybyte": resolve(pb/"Cargo.toml"),
        "paired": resolve(manifest),
        "scidvault": resolve(scid/"Cargo.toml"),
    }
    assert len(set(ids.values())) == 1, ids
    if a.resolve_only:
        print(json.dumps({"resolution_only":True,"pins":PINS,"identities":ids},indent=2))
        return
    run("cargo","test","--locked","--manifest-path",cb/"Cargo.toml","-p","cbvault",
        "--lib","--test","query_annotations_shared","--test","query_game_data","--test","query_position","--test","query_material_shared")
    run("cargo","test","--locked","--manifest-path",pb/"Cargo.toml","-p","plybyte",
        "--features","native,cbvault,research","--test","native_preview","--test","canonical_native")
    run("cargo","test","--locked","--manifest-path",manifest,"--test","annotation_pair","--test","direct_native")
    run("cargo","test","--locked","--manifest-path",scid/"Cargo.toml","--all-features")
    (scratch/"receipt.json").write_text(json.dumps({"passed":True,"pins":PINS,"common_and_gigachess_ids":ids,
        "registry_gigachess":True,"chessdb_revision":subprocess.check_output(["git","-C",str(ROOT),"rev-parse","HEAD"],text=True).strip()},indent=2)+"\n")

if __name__ == "__main__":
    main()
