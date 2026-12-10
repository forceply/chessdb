#!/usr/bin/env python3
"""Publish the approved dependency-ordered foundation, never a driver.

Default is receipt validation only. Publication requires the gated release
workflow and the exact source/tag plus real registry prerequisites.
"""
import argparse, hashlib, json, os, pathlib, subprocess, tempfile, time
import tomllib, urllib.error, urllib.request

ROOT=pathlib.Path(__file__).resolve().parents[1]
ORDER=("chessdb","chessdb-exec","chessdb-conformance")
PLATFORMS=("linux-x64","linux-arm64","mac-x64","mac-arm64","win-x64","win-arm64","msrv")
def run(*args,**kw):
    subprocess.run(args,cwd=ROOT,check=True,**kw)
def hashfile(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
def registry(name,version):
    req=urllib.request.Request(f"https://crates.io/api/v1/crates/{name}/{version}",headers={"User-Agent":"ForcePly ChessDB publication verification (https://github.com/forceply/chessdb)"})
    try:
        with urllib.request.urlopen(req,timeout=30) as f:
            return json.load(f)["version"]
    except urllib.error.HTTPError as e:
        if e.code==404:return None
        raise
def verify_registry(item,name,wait=False):
    for _ in range(24 if wait else 1):
        found=registry(name,item["version"])
        if found is not None:
            assert not found["yanked"] and found["checksum"]==item["sha256"],(name,"registry archive identity")
            req=urllib.request.Request(f"https://static.crates.io/crates/{name}/{name}-{item['version']}.crate",
                headers={"User-Agent":"ForcePly ChessDB publication verification (https://github.com/forceply/chessdb)"})
            with urllib.request.urlopen(req,timeout=30) as f:
                assert hashlib.sha256(f.read()).hexdigest()==item["sha256"],(name,"downloaded archive identity")
            return True
        if wait:time.sleep(5)
    return False
def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("evidence",type=pathlib.Path)
    action=p.add_mutually_exclusive_group()
    action.add_argument("--publish-crate",choices=ORDER)
    action.add_argument("--verify-published",action="store_true")
    a=p.parse_args()
    evidence=a.evidence.resolve()
    staged=evidence/"staged-actual-archives"
    receipt=json.loads((staged/"receipt.json").read_text())
    sha=subprocess.check_output(["git","rev-parse","HEAD"],cwd=ROOT,text=True).strip()
    version=tomllib.loads((ROOT/"Cargo.toml").read_text())["package"]["version"]
    assert receipt["qualification"]["source"]==sha
    assert receipt["gigachess"]["version"]=="0.5.0"
    assert receipt["gigachess"]["source"]=="251be2479f586ce07c5610fd2e8c8f65f30ea809"
    assert receipt["gigachess"]["sha256"]=="5c203dc908a19451d351c1429373c31ba51517025138b068de6073cc17c7d9ed"
    for name in ("gigachess",*ORDER):
        assert hashfile(staged/"archives"/receipt[name]["archive"])==receipt[name]["sha256"]
        if name in ORDER:assert receipt[name]["version"]==version
    assert receipt["qualification"]["archive_consumer"] and receipt["qualification"]["registry_only"]
    for platform in PLATFORMS:
        r=json.loads((evidence/f"archive-platform-{platform}"/"receipt.json").read_text())
        assert r["qualification"]["source"]==sha
        assert r["qualification"]["actual_archive_tests"] and r["qualification"]["registry_only"]
        for name in ("gigachess",*ORDER):assert r[name]==receipt[name]
    print("Exact foundation archive and seven platform receipts validated:",sha,version)
    if not (a.publish_crate or a.verify_published):return
    assert os.environ.get("GITHUB_REPOSITORY")=="forceply/chessdb"
    assert os.environ.get("GITHUB_REF_TYPE")=="tag"
    assert os.environ.get("GITHUB_REF_NAME")=="v"+version
    run("python3","ci/check-tag.py")
    assert verify_registry(receipt["gigachess"],"gigachess"),"Publish and verify approved GigaChess prerequisite first"
    if a.publish_crate:
        name=a.publish_crate
        for prior in ORDER[:ORDER.index(name)]:
            assert verify_registry(receipt[prior],prior),("missing approved prerequisite",prior)
        if verify_registry(receipt[name],name):
            print("Already published with exact approved bytes:",name)
            return
        run("cargo","package","--locked","--no-verify","-p",name)
        artifact=ROOT/"target/package"/receipt[name]["archive"]
        assert hashfile(artifact)==receipt[name]["sha256"],(name,"reproduced archive mismatch")
        run("cargo","publish","--locked","-p",name)
        assert verify_registry(receipt[name],name,wait=True),(name,"registry confirmation")
        return
    for name in ORDER:
        assert verify_registry(receipt[name],name),("missing approved publication",name)
    # Independent ordinary registry consumer, with empty Cargo home and
    # no temporary registry/path/git replacement.
    with tempfile.TemporaryDirectory(prefix="chessdb-final-registry-") as tmp:
        root=pathlib.Path(tmp)
        consumer=root/"consumer";(consumer/"src").mkdir(parents=True)
        (consumer/"Cargo.toml").write_text(
            '[package]\nname="forceply-registry-consumer"\nversion="0.0.0"\nedition="2024"\n[dependencies]\n'
            + '\n'.join(f'{n}="={version}"' for n in ORDER)+'\n')
        (consumer/"src/main.rs").write_text((ROOT/"crates/chessdb-conformance/examples/minimal_driver.rs").read_text())
        env={**os.environ,"CARGO_HOME":str(root/"cargo-home"),"CARGO_TARGET_DIR":str(root/"target")}
        env.pop("CARGO_REGISTRY_TOKEN",None)
        run("cargo","run","--release","--manifest-path",str(consumer/"Cargo.toml"),env=env)
        lock=tomllib.loads((consumer/"Cargo.lock").read_text())["package"]
        for name in ("gigachess",*ORDER):
            rows=[x for x in lock if x["name"]==name]
            assert len(rows)==1 and rows[0]["checksum"]==receipt[name]["sha256"]
            assert rows[0]["source"]=="registry+https://github.com/rust-lang/crates.io-index"
    print("All three published packages and independent registry consumer verified")
if __name__=="__main__":main()
