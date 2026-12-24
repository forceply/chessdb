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
STAGED_GIGA = None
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
    if "[patch.crates-io]" not in text:
        text += "\n[patch.crates-io]\n"
    start = text.index("[patch.crates-io]")
    before = text[:start]
    rest_lines = text[start:].splitlines()[1:]
    patch_lines = []
    tail_lines = []
    in_tail = False
    for line in rest_lines:
        if not in_tail and line.strip().startswith("["):
            in_tail = True
        if in_tail:
            tail_lines.append(line)
        else:
            patch_lines.append(line)
    assert all(not line.strip() or line.strip().startswith("#") or "=" in line for line in patch_lines)
    overrides = {"chessdb": ROOT, "chessdb-exec": ROOT/"crates/chessdb-exec", "chessdb-conformance": ROOT/"crates/chessdb-conformance"}
    if STAGED_GIGA is not None:overrides["gigachess"] = STAGED_GIGA
    if cb is not None:
        for name in ("cbvault", "cbvault-format", "cbvault-chess"):
            overrides[name] = cb/"crates"/name
    # Use the approved registry GigaChess, or the explicitly selected diagnostic source.
    # Preserve unrelated patch entries; never silently replace them.
    before += "[patch.crates-io]\n"
    for line in patch_lines:
        if "=" not in line or line.split("=", 1)[0].strip() not in {*overrides, "gigachess"}:
            before += line + "\n"
    before += "".join(n+" = { path = "+json.dumps(str(p))+" }\n" for n,p in overrides.items())
    if tail_lines:
        before += "\n" + "\n".join(tail_lines) + "\n"
    tomllib.loads(before)
    path.write_text(before)

def patch_scid_manifest(path):
    text = path.read_text()
    manifest = tomllib.loads(text)
    source = {**manifest["dependencies"], **manifest.get("dev-dependencies",{})}
    if isinstance(source.get("chessdb"), dict) and "git" in source["chessdb"]:
        for name, local in (("chessdb", ROOT), ("chessdb-exec", ROOT/"crates/chessdb-exec"),("chessdb-conformance",ROOT/"crates/chessdb-conformance")):
            assert source[name]["git"].endswith("/chessdb.git")
            text, count = re.subn(r"(?m)^"+re.escape(name)+r" = \{[^\n]+\}$",
                                 lambda _: name+" = { path = "+json.dumps(str(local))+" }", text)
            assert count == 1, name
        if "[patch.crates-io]" in text:
            start=text.index("[patch.crates-io]")
            assert not re.search(r"(?m)^\[",text[start+len("[patch.crates-io]"):])
            text=text[:start]
        if STAGED_GIGA is not None:
            text+="\n[patch.crates-io]\ngigachess = { path = "+json.dumps(str(STAGED_GIGA))+" }\n"
        tomllib.loads(text)
        path.write_text(text)
    else:
        # ScidVault 0.2.0 is deliberately still on the previous published
        # foundation. This is an explicit forward-compatibility probe on the
        # disposable checkout, not a migration or edit of the released driver.
        baseline = PINS["scidvault_registry_baseline"]
        for name, old, new in [
            ("chessdb", baseline["chessdb"], COMMON_VERSION),
            ("chessdb-exec", baseline["chessdb"], COMMON_VERSION),
            ("chessdb-conformance", baseline["chessdb"], COMMON_VERSION),
            ("gigachess", baseline["gigachess"], PINS["gigachess"]),
        ]:
            assert source[name]["version"] == "=" + old, (name, source[name])
            pattern = (r"(?m)^(" + re.escape(name) + r' = \{[^\n]*?version = ")='
                       + re.escape(old) + r'(".*)$')
            text, count = re.subn(pattern, lambda m: m[1] + "=" + new + m[2], text)
            assert count == 1, (name, count)
        tomllib.loads(text)
        path.write_text(text)
        patch_manifest(path)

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
    conformance = [p for p in meta["packages"] if p["name"] == "chessdb-conformance"]
    assert len(conformance) <= 1, conformance
    if conformance:
        assert conformance[0]["version"] == COMMON_VERSION
        assert pathlib.Path(conformance[0]["manifest_path"]).resolve() == ROOT/"crates/chessdb-conformance/Cargo.toml"
    gc = [p for p in meta["packages"] if p["name"]=="gigachess"]
    assert len(gc)==1 and gc[0]["version"]==PINS["gigachess"],gc
    if STAGED_GIGA is None:
        assert gc[0]["source"]=="registry+https://github.com/rust-lang/crates.io-index"
    else:
        assert pathlib.Path(gc[0]["manifest_path"]).resolve()==STAGED_GIGA/"Cargo.toml"
    return common[0]["id"], gc[0]["id"]

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("scratch", type=pathlib.Path)
    p.add_argument("--registry-gigachess", action="store_true",
                   help="Require published upstream identity.")
    p.add_argument("--resolve-only", action="store_true", help="Check exact dependency identities without compiling.")
    p.add_argument("--staged-gigachess", action="store_true",
                   help="Diagnostic exact-source upstream override before registry publication.")
    a = p.parse_args()
    assert not (a.staged_gigachess and a.registry_gigachess)
    global STAGED_GIGA
    scratch = a.scratch.resolve()
    scratch.mkdir(parents=True, exist_ok=False)
    if a.staged_gigachess:
        STAGED_GIGA=scratch/"gigachess"
        STAGED_GIGA.mkdir()
        run("git","init","-q",STAGED_GIGA)
        run("git","-C",STAGED_GIGA,"fetch","--depth=1","https://github.com/forceply/gigachess-rs.git",PINS["gigachess_revision"])
        run("git","-C",STAGED_GIGA,"checkout","--detach","FETCH_HEAD")
        assert subprocess.check_output(["git","-C",str(STAGED_GIGA),"rev-parse","HEAD"],text=True).strip()==PINS["gigachess_revision"]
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
        "scidvault_qualification":"disposable manifest forward-compatibility probe; no published driver migration",
        "registry_gigachess":STAGED_GIGA is None,"chessdb_revision":subprocess.check_output(["git","-C",str(ROOT),"rev-parse","HEAD"],text=True).strip()},indent=2)+"\n")

if __name__ == "__main__":
    main()
