#!/usr/bin/env python3
"""Qualify the exact public native baselines against this checkout.

Disposable CI checkouts only: never modify a contributor's branches or the
accepted dependency pins. The independent historical comparator stays
pinned to its own old implementation.
"""
import argparse
import json
import pathlib
import re
import subprocess
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[1]
PINS = json.loads((ROOT / "ci/downstream-pins.json").read_text())

def run(*args, **kwargs):
    subprocess.run([str(a) for a in args], check=True, **kwargs)

def checkout(name, root):
    dst = root / name
    dst.mkdir()
    run("git", "init", "-q", dst)
    run("git", "-C", dst, "fetch", "--depth=1", "https://github.com/itshak/" + name + ".git", PINS[name])
    run("git", "-C", dst, "checkout", "--detach", "FETCH_HEAD")
    assert subprocess.check_output(["git", "-C", str(dst), "rev-parse", "HEAD"], text=True).strip() == PINS[name]
    return dst

def rewrite_manifests(repo, cb, common):
    common_pin = PINS["previous_common"]
    gc_pin = PINS["previous_gigachess"]
    cb_pin = PINS["cbvault"]
    changes = 0
    for name in subprocess.check_output(["git", "-C", str(repo), "ls-files", "*Cargo.toml"], text=True).splitlines():
        p = repo / name
        old = p.read_text()
        text = old
        text = re.sub(r'\{\s*git\s*=\s*"https://github\.com/itshak/plybyte\.git"\s*,\s*rev\s*=\s*"' + common_pin + r'"\s*\}',
                      '{ package = "chessdb", path = ' + json.dumps(str(common)) + ' }', text)
        text = re.sub(r'\{\s*git\s*=\s*"https://github\.com/itshak/gigachess-rs\.git"\s*,\s*rev\s*=\s*"' + gc_pin + r'"\s*\}',
                      '"=' + PINS["gigachess"] + '"', text)
        if repo != cb:
            for dep in ("cbvault", "cbvault-format", "cbvault-fixtures", "cbvault-chess"):
                pattern = r'(?m)^(' + dep + r'\s*=\s*)\{\s*git\s*=\s*"https://github\.com/itshak/cbvault\.git"\s*,\s*rev\s*=\s*"' + cb_pin + r'"([^}]*)\}'
                text = re.sub(pattern, lambda m: m[1] + "{ path = " + json.dumps(str(cb / "crates" / dep)) + m[2] + "}", text)
        if old != text:
            p.write_text(text)
            tomllib.loads(text)
            changes += 1
    assert changes, repo

def resolve(manifest):
    run("cargo", "update", "--workspace", "--manifest-path", manifest)
    meta = json.loads(subprocess.check_output(["cargo", "metadata", "--locked", "--format-version", "1", "--manifest-path", str(manifest)]))
    common = [p for p in meta["packages"] if p["name"] == "chessdb"]
    assert len(common) == 1 and common[0]["version"] == "0.1.0", common
    assert pathlib.Path(common[0]["manifest_path"]).resolve() == ROOT / "Cargo.toml"
    assert not any(p["name"] == "chessdb-core-poc" for p in meta["packages"])
    return common[0]["id"]

def main():
    p = argparse.ArgumentParser(description=__doc__)
    p.add_argument("scratch", type=pathlib.Path)
    a = p.parse_args()
    scratch = a.scratch.resolve()
    scratch.mkdir(parents=True, exist_ok=False)
    cb = checkout("cbvault", scratch)
    pb = checkout("plybyte", scratch)
    rewrite_manifests(cb, cb, ROOT)
    rewrite_manifests(pb, cb, ROOT)
    # Exercise direct public nominal type identity as well as the existing
    # independent native annotation membership and attachment fixture.
    manifest = pb / "research/shared-api-consumer/Cargo.toml"
    text = manifest.read_text().replace("[dependencies]\n", "[dependencies]\nchessdb = { path = " + json.dumps(str(ROOT)) + " }\n", 1)
    manifest.write_text(text)
    fixture = manifest.parent / "tests/annotation_pair.rs"
    text = fixture.read_text()
    fixture.write_text(text + """
#[test]
fn independent_public_query_identity() {
    let q = chessdb::query::Query::new(chessdb::query::Expr::True);
    let _: &cbvault::query::native_expression::contracts::Query = &q;
    let _: &plybyte::native_query::Query = &q;
    let board = gigachess::Board::startpos();
    let _ = chessdb::query::ExactPosition::from_board(&board);
}
""")
    ids = {
        "cbvault": resolve(cb / "Cargo.toml"),
        "plybyte": resolve(pb / "Cargo.toml"),
        "paired": resolve(manifest),
    }
    assert len(set(ids.values())) == 1, ids
    run("cargo", "test", "--locked", "--manifest-path", cb / "Cargo.toml", "-p", "cbvault",
        "--lib", "--test", "query_annotations_shared", "--test", "query_game_data", "--test", "query_position")
    run("cargo", "test", "--locked", "--manifest-path", pb / "Cargo.toml", "-p", "plybyte",
        "--features", "cbvault", "--test", "native_preview")
    run("cargo", "test", "--locked", "--manifest-path", manifest, "--test", "annotation_pair")
    (scratch / "receipt.json").write_text(json.dumps({"passed": True, "pins": PINS, "common_ids": ids,
        "chessdb_revision": subprocess.check_output(["git", "-C", str(ROOT), "rev-parse", "HEAD"], text=True).strip()}, indent=2) + "\n")

if __name__ == "__main__":
    main()
