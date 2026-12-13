#!/usr/bin/env python3
"""Qualify actual .crate archives using an ephemeral loopback sparse registry.

No publishing, registry credentials, git/path dependency overrides or source
substitution. Staged index records describe the actual normalized archives;
other dependencies are the ordinary crates.io entries, with Cargo checksums.
"""
import argparse
import hashlib
import http.server
import json
import os
import pathlib
import re
import subprocess
import tarfile
import threading
import tomllib
import urllib.error
import urllib.request

ROOT = pathlib.Path(__file__).resolve().parents[1]
GIGA_SHA = "76dab009047e4e852b204f230fa4eb25ac49e82c"
GIGA_HASH = "22c969da2e614fc4d78290ac210ccd406aa9c7d739896bdca9e9d16819118c5c"

def run(*args, cwd=ROOT, env=None):
    subprocess.run([str(a) for a in args], cwd=cwd, env=env, check=True)

def capture(*args, cwd=ROOT, env=None):
    return subprocess.check_output([str(a) for a in args], cwd=cwd, env=env, text=True)

def digest(p):
    with p.open("rb") as f:
        return hashlib.file_digest(f, "sha256").hexdigest()

def archive_manifest(path):
    with tarfile.open(path) as t:
        prefix = path.name.removesuffix(".crate")
        m = tomllib.loads(t.extractfile(prefix+"/Cargo.toml").read().decode())
        vcs = json.load(t.extractfile(prefix+"/.cargo_vcs_info.json"))
        files = t.getnames()
    return m, vcs, files

def index_record(archive):
    m, vcs, files = archive_manifest(archive)
    p = m["package"]
    deps = []
    def collect(tables, target):
        for table, kind in (("dependencies","normal"),("dev-dependencies","dev"),("build-dependencies","build")):
            for key, dep in tables.get(table,{}).items():
                if isinstance(dep,str): dep = {"version":dep}
                assert "path" not in dep and "git" not in dep, (key,dep)
                deps.append({"name":key,"req":dep["version"],"features":dep.get("features",[]),
                             "optional":dep.get("optional",False),"default_features":dep.get("default-features",True),
                             "target":target,"kind":kind,"registry":None,
                             "package":dep.get("package")})
    collect(m,None)
    for target, tables in m.get("target",{}).items(): collect(tables,target)
    entry={"name":p["name"],"vers":p["version"],"deps":deps,"cksum":digest(archive),
           "features":{},"features2":m.get("features",{}),"v":2,"yanked":False,
           "links":p.get("links"),"rust_version":p.get("rust-version")}
    return entry,vcs,files

def index_path(n):
    n=n.lower()
    if len(n)<=2:return str(len(n))+"/"+n
    if len(n)==3:return "3/"+n[0]+"/"+n
    return n[:2]+"/"+n[2:4]+"/"+n

def main():
    p=argparse.ArgumentParser(description=__doc__)
    group=p.add_mutually_exclusive_group(required=True)
    group.add_argument("--giga",type=pathlib.Path)
    group.add_argument("--verified-input",type=pathlib.Path,
                       help="Previously generated archive and receipt directory from this workflow.")
    p.add_argument("--scratch",type=pathlib.Path,required=True)
    p.add_argument("--evidence",type=pathlib.Path,required=True)
    a=p.parse_args()
    scratch=a.scratch.resolve()
    evidence=a.evidence.resolve()
    scratch.mkdir(parents=True,exist_ok=False)
    evidence.mkdir(parents=True,exist_ok=True)
    archives=evidence/"archives";archives.mkdir()
    entries={}
    payloads={}
    receipt={}
    def stage(archive, expected_source):
        entry,vcs,files=index_record(archive)
        assert vcs["git"]["sha1"]==expected_source and not vcs["git"].get("dirty"),vcs
        n,v=entry["name"],entry["vers"]
        assert (n,v) not in payloads
        assert any(f.endswith("/LICENSE") for f in files)
        dst=archives/archive.name
        dst.write_bytes(archive.read_bytes())
        entries[index_path(n)]=entry
        payloads[n,v]=dst
        receipt[n]={"version":v,"sha256":entry["cksum"],"bytes":dst.stat().st_size,
                    "source":expected_source,"archive":dst.name}
        (evidence/"receipt.json").write_text(json.dumps(receipt,indent=2)+"\n")
    sha=capture("git","rev-parse","HEAD").strip()
    root_manifest=tomllib.loads((ROOT/"Cargo.toml").read_text())
    version=root_manifest["package"]["version"]
    if a.verified_input:
        incoming=json.loads((a.verified_input/"receipt.json").read_text())
        assert incoming["qualification"]["source"]==sha
        assert incoming["chessdb"]["version"]==version,(incoming["chessdb"]["version"],version)
        for n in ("gigachess","chessdb","chessdb-exec","chessdb-conformance"):
            item=incoming[n]
            archive=a.verified_input/"archives"/item["archive"]
            assert digest(archive)==item["sha256"]
            stage(archive,GIGA_SHA if n=="gigachess" else sha)
            assert receipt[n]==item
        assert receipt["gigachess"]["sha256"]==GIGA_HASH
    else:
        assert digest(a.giga)==GIGA_HASH
        stage(a.giga,GIGA_SHA)
    class Handler(http.server.BaseHTTPRequestHandler):
        def log_message(self, fmt, *args): pass
        def do_GET(self):
            path=self.path.split("?",1)[0].lstrip("/")
            try:
                if path=="config.json":
                    raw=json.dumps({"dl":f"http://127.0.0.1:{self.server.server_port}/crates/{{crate}}/{{version}}/download"}).encode()
                elif path.startswith("crates/"):
                    _,n,v,last=path.split("/")
                    assert last=="download" and re.fullmatch(r"[A-Za-z0-9_-]+",n) and re.fullmatch(r"[A-Za-z0-9.+_-]+",v)
                    if (n,v) in payloads: raw=payloads[n,v].read_bytes()
                    else:
                        with urllib.request.urlopen(f"https://static.crates.io/crates/{n}/{n}-{v}.crate",timeout=45) as res: raw=res.read()
                else:
                    assert re.fullmatch(r"[a-z0-9_/-]+",path) and ".." not in path
                    entry=entries.get(path)
                    try:
                        with urllib.request.urlopen("https://index.crates.io/"+path,timeout=45) as res: raw=res.read()
                    except urllib.error.HTTPError as e:
                        if e.code!=404 or entry is None: raise
                        raw=b""
                    if entry is not None:
                        prior=[json.loads(line) for line in raw.splitlines() if line]
                        # Refuse to shadow an already published version unless bytes match.
                        for old in prior:
                            if old["vers"]==entry["vers"]:
                                assert old["cksum"]==entry["cksum"], (path,entry["vers"])
                        prior=[x for x in prior if x["vers"]!=entry["vers"]]+[entry]
                        raw=("".join(json.dumps(x,separators=(",",":"))+"\n" for x in prior)).encode()
                self.send_response(200)
                self.send_header("Content-Length",str(len(raw)))
                self.end_headers();self.wfile.write(raw)
            except urllib.error.HTTPError as e:
                self.send_error(e.code)
            except Exception as e:
                self.send_error(500,str(e))
    server=http.server.ThreadingHTTPServer(("127.0.0.1",0),Handler)
    thread=threading.Thread(target=server.serve_forever,daemon=True);thread.start()
    def home(name):
        d=scratch/name;d.mkdir()
        (d/"config.toml").write_text('[source.crates-io]\nreplace-with = "staged"\n[source.staged]\nregistry = "sparse+http://127.0.0.1:'+str(server.server_port)+'/"\n')
        return dict(os.environ,CARGO_HOME=str(d),CARGO_TARGET_DIR=str(scratch/"target"),CARGO_INCREMENTAL="0")
    try:
        if not a.verified_input:
            env=home("packager")
            manifest=tomllib.loads((ROOT/"Cargo.toml").read_text())
            assert "patch" not in manifest
            # Package the exact workspace source in dependency order.
            for n in ["chessdb","chessdb-exec","chessdb-conformance"]:
                run("cargo","package","--locked","--no-verify","-p",n,env=env)
                stage(scratch/"target/package"/f"{n}-{version}.crate",sha)
        # From an empty Cargo home and no source paths, test the actual
        # packaged README example first in a contract-only consumer.
        consumer=scratch/"consumer";(consumer/"src").mkdir(parents=True)
        cargo=consumer/"Cargo.toml"
        cargo.write_text(f'[package]\nname="staged-contract-consumer"\nversion="0.0.0"\nedition="2024"\nrust-version="1.88"\n[dependencies]\nchessdb={{version="={version}",default-features=false}}\n')
        with tarfile.open(payloads["chessdb",version]) as t:
            readme=t.extractfile(f"chessdb-{version}/README.md").read().decode()
        fence = chr(96) * 3
        sample=readme.split(fence+"rust\n",1)[1].split(fence,1)[0]
        (consumer/"src/main.rs").write_text("fn main() {\n"+sample+"\n}\n")
        env=home("consumer-home")
        run("cargo","run","--release",cwd=consumer,env=env)
        tree=capture("cargo","tree","-e","normal,build",cwd=consumer,env=env)
        (evidence/"core-tree.txt").write_text(tree)
        assert not re.search(r"rayon|crossbeam|chessdb-exec|chessdb-conformance",tree),tree
        assert "gigachess v0.5.1" in tree,tree
        # Install both optional packages by actual registry identity.
        with cargo.open("a") as f:f.write(f'chessdb-exec="={version}"\nchessdb-conformance="={version}"\n')
        with tarfile.open(payloads["chessdb-conformance",version]) as t:
            source=t.extractfile(f"chessdb-conformance-{version}/examples/minimal_driver.rs").read().decode()
        (consumer/"src/main.rs").write_text(source)
        run("cargo","run","--release",cwd=consumer,env=env)
        meta=json.loads(capture("cargo","metadata","--locked","--format-version","1",cwd=consumer,env=env))
        lock=tomllib.loads((consumer/"Cargo.lock").read_text())
        for n,v in [(n,r["version"]) for n,r in receipt.items()]:
            rows=[x for x in lock["package"] if x["name"]==n]
            assert len(rows)==1 and rows[0]["version"]==v and rows[0]["checksum"]==receipt[n]["sha256"],rows
            pkg=[x for x in meta["packages"] if x["name"]==n]
            assert len(pkg)==1 and pkg[0]["source"] and pkg[0]["source"].startswith("registry+"),pkg
        (evidence/"consumer.lock").write_bytes((consumer/"Cargo.lock").read_bytes())
        (evidence/"consumer-tree.txt").write_text(capture("cargo","tree","--locked","-e","normal,build",cwd=consumer,env=env))
        if a.verified_input:
            # Test the exact archived sources rather than source workspace.
            # All cross-package deps resolve through the staged registry.
            tests=scratch/"archive-tests";tests.mkdir()
            env=home("archive-test-home")
            for n in ("chessdb","chessdb-exec","chessdb-conformance"):
                archive=payloads[n,version]
                with tarfile.open(archive) as t:
                    t.extractall(tests,filter="data")
                root=tests/f"{n}-{version}"
                for features in ("--all-features","--no-default-features"):
                    run("cargo","test","--locked",features,cwd=root,env=env)
            run("cargo","test","--locked","--release","--test","checked_move_validation","--","--ignored",
                cwd=tests/f"chessdb-{version}",env=env)
            verified="actual_archive_tests"
        else:
            run("cargo","test","--locked","--workspace","--all-features",env=env)
            run("cargo","test","--locked","--workspace","--no-default-features",env=env)
            verified="workspace_tests"
        receipt["qualification"]={"archive_consumer":True,"core_only_dependency_isolation":True,verified:True,
                                  "registry_only":True,"source":sha,
                                  "rustc":capture("rustc","-vV").strip()}
        (evidence/"receipt.json").write_text(json.dumps(receipt,indent=2)+"\n")
    finally:
        server.shutdown();server.server_close()
if __name__=="__main__": main()
