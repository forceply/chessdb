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
    assert m["dependencies"]["gigachess"]["version"] == manifest["dependencies"]["gigachess"]
    assert set(m["dependencies"]) == {"gigachess","unicode-normalization","serde"}
    assert m["dependencies"]["serde"]["optional"]
    assert all("git" not in dep and "path" not in dep for dep in m["dependencies"].values())
    for name in ("README.md","LICENSE","NOTICE","CHANGELOG.md","docs/backend-integration.md","examples/typed_query.rs","examples/minimal_driver.rs"):
        assert (unpack/name).is_file(), name
    consumer = d/"consumer"
    (consumer/"src").mkdir(parents=True)
    (consumer/"Cargo.toml").write_text('[package]\nname="chessdb-external-consumer"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nchessdb={path='+json.dumps(str(unpack))+'}\n')
    for example in ("typed_query.rs", "minimal_driver.rs"):
        shutil.copyfile(unpack/"examples"/example,consumer/"src/main.rs")
        subprocess.run(["cargo","run","--manifest-path",str(consumer/"Cargo.toml")],check=True)
receipt = {"name": "chessdb", "version": version, "sha256": hashlib.sha256(archive.read_bytes()).hexdigest(),
           "bytes": archive.stat().st_size, "external_archive_consumer": True}
(ROOT/"target/package/receipt.json").write_text(json.dumps(receipt,indent=2)+"\n")
print(json.dumps(receipt))
