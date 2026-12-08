#!/usr/bin/env python3
"""Verify the actual .crate and compile a fresh consumer from its contents."""
import hashlib
import json
import pathlib
import shutil
import subprocess
import tarfile
import tempfile
import tomllib

ROOT = pathlib.Path(__file__).resolve().parents[1]
manifest = tomllib.loads((ROOT/"Cargo.toml").read_text())
version = manifest["package"]["version"]
archive = ROOT/"target/package"/f"chessdb-{version}.crate"
subprocess.run(["cargo","package","--locked"], cwd=ROOT, check=True)
assert archive.is_file()
with tempfile.TemporaryDirectory(prefix="chessdb-package-") as tmp:
    d = pathlib.Path(tmp)
    with tarfile.open(archive) as t:
        t.extractall(d, filter="data")
    unpack = d / f"chessdb-{version}"
    m = tomllib.loads((unpack/"Cargo.toml").read_text())
    assert m["package"]["name"] == "chessdb" and m["package"]["version"] == version
    assert m["dependencies"]["gigachess"]["version"] == manifest["dependencies"]["gigachess"]["version"]
    assert m["dependencies"]["gigachess"].get("default-features", True) == manifest["dependencies"]["gigachess"].get("default-features", True)
    assert set(m["dependencies"]) == {"gigachess","unicode-normalization","serde"}
    assert m["dependencies"]["serde"]["optional"]
    assert all("git" not in dep and "path" not in dep for dep in m["dependencies"].values())
    for name in ("README.md","LICENSE","NOTICE","CHANGELOG.md","docs/backend-integration.md","examples/typed_query.rs"):
        assert (unpack/name).is_file(), name
    consumer = d/"consumer"
    (consumer/"src").mkdir(parents=True)
    (consumer/"Cargo.toml").write_text('[package]\nname="chessdb-external-consumer"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nchessdb={path='+json.dumps(str(unpack))+'}\n')
    shutil.copyfile(unpack/"examples/typed_query.rs",consumer/"src/main.rs")
    subprocess.run(["cargo","run","--manifest-path",str(consumer/"Cargo.toml")],check=True)
    # The independent minimal driver now belongs to conformance, not core.
    # Compile it against the actual extracted archive, not the checkout.
    conformance = d/"conformance"
    (conformance/"src").mkdir(parents=True)
    shutil.copyfile(ROOT/"crates/chessdb-conformance/src/lib.rs", conformance/"src/lib.rs")
    (conformance/"Cargo.toml").write_text(
        '[package]\nname="chessdb-conformance"\nversion='+json.dumps(version)+'\nedition="2024"\n[dependencies]\nchessdb={path='+json.dumps(str(unpack))+',default-features=false}\n')
    with (consumer/"Cargo.toml").open("a") as f:
        f.write('chessdb-conformance={path='+json.dumps(str(conformance))+'}\n')
    shutil.copyfile(ROOT/"crates/chessdb-conformance/examples/minimal_driver.rs",consumer/"src/main.rs")
    subprocess.run(["cargo","run","--manifest-path",str(consumer/"Cargo.toml")],check=True)
    # Published GigaChess must independently satisfy the same checked-move
    # oracle; a workspace Git patch cannot establish archive correctness.
    for args in ([], ["--", "--ignored"]):
        subprocess.run(["cargo","test","--release","--manifest-path",str(unpack/"Cargo.toml"),"--test","checked_move_validation",*args],check=True)
receipt = {"name": "chessdb", "version": version, "sha256": hashlib.sha256(archive.read_bytes()).hexdigest(),
           "bytes": archive.stat().st_size, "external_archive_consumer": True}
(ROOT/"target/package/receipt.json").write_text(json.dumps(receipt,indent=2)+"\n")
print(json.dumps(receipt))
