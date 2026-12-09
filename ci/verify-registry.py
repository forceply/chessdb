#!/usr/bin/env python3
"""Verify exact published package bytes and install from crates.io only."""
import argparse
import hashlib
import json
import pathlib
import subprocess
import tempfile
import time
import tomllib
import urllib.error
import urllib.request

root=pathlib.Path(__file__).resolve().parents[1]
version=tomllib.loads((root/"Cargo.toml").read_text())["package"]["version"]
archive=root/"target/package"/f"chessdb-{version}.crate"
expected=hashlib.sha256(archive.read_bytes()).hexdigest()
def lookup():
    req=urllib.request.Request(f"https://crates.io/api/v1/crates/chessdb/{version}",
                               headers={"User-Agent":"ChessDB release verification (https://github.com/forceply/chessdb)"})
    try:
        with urllib.request.urlopen(req,timeout=20) as f:
            return json.load(f)["version"]
    except urllib.error.HTTPError as exc:
        if exc.code == 404: return None
        raise
def checked(v):
    assert not v["yanked"], v
    assert v["checksum"]==expected, "Published archive differs from approved tag package"
    print("Verified registry checksum",expected)
p=argparse.ArgumentParser(description=__doc__)
p.add_argument("--before-publish",action="store_true")
args=p.parse_args()
if args.before_publish:
    v=lookup()
    if v is not None: checked(v)
    with open(__import__("os").environ["GITHUB_OUTPUT"],"a") as f:
        f.write("already_published="+str(v is not None).lower()+"\n")
else:
    for _ in range(20):
        v=lookup()
        if v is not None: break
        time.sleep(5)
    else: raise RuntimeError("Registry did not confirm published version")
    checked(v)
    with tempfile.TemporaryDirectory(prefix="chessdb-registry-") as tmp:
        d=pathlib.Path(tmp)
        (d/"src").mkdir()
        (d/"Cargo.toml").write_text('[package]\nname="chessdb-registry-consumer"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nchessdb="='+version+'"\n')
        (d/"src/main.rs").write_text((root/"examples/typed_query.rs").read_text())
        subprocess.run(["cargo","run","--manifest-path",str(d/"Cargo.toml")],check=True)
        metadata=json.loads(subprocess.check_output(["cargo","metadata","--format-version","1","--manifest-path",str(d/"Cargo.toml")]))
        c=[x for x in metadata["packages"] if x["name"]=="chessdb"]
        assert len(c)==1 and c[0]["source"]=="registry+https://github.com/rust-lang/crates.io-index"
    print("Registry-only external consumer passed")
