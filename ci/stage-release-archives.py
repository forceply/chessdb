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
GIGA_SHA = "da6d5cbbdb7ca3e44fb498ba7bad3c4b4377b2a1"
GIGA_HASH = "86ddacfce2f9699c2237ba44d2722c5b36b992440e31315339cfc37fc8b4d375"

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
    p.add_argument("--giga",type=pathlib.Path,required=True)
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
        env=home("packager")
        sha=capture("git","rev-parse","HEAD").strip()
        manifest=tomllib.loads((ROOT/"Cargo.toml").read_text())
        assert "patch" not in manifest
        # Package the exact workspace source in dependency order. Each
        # following archive can resolve the prior actual package in registry.
        for n in ["chessdb","chessdb-exec","chessdb-conformance"]:
            run("cargo","package","--locked","--no-verify","-p",n,env=env)
            stage(scratch/"target/package"/f"{n}-0.3.0.crate",sha)
        # From an empty Cargo home and no source paths, test the actual
        # packaged README example first in a contract-only consumer.
        consumer=scratch/"consumer";(consumer/"src").mkdir(parents=True)
        cargo=consumer/"Cargo.toml"
        cargo.write_text('[package]\nname="staged-contract-consumer"\nversion="0.0.0"\nedition="2024"\n[dependencies]\nchessdb={version="=0.3.0",default-features=false}\n')
        with tarfile.open(payloads["chessdb","0.3.0"]) as t:
            readme=t.extractfile("chessdb-0.3.0/README.md").read().decode()
        fence = chr(96) * 3
        sample=readme.split(fence+"rust\n",1)[1].split(fence,1)[0]
        (consumer/"src/main.rs").write_text("fn main() {\n"+sample+"\n}\n")
        env=home("consumer-home")
        run("cargo","run","--release",cwd=consumer,env=env)
        tree=capture("cargo","tree","-e","normal,build",cwd=consumer,env=env)
        (evidence/"core-tree.txt").write_text(tree)
        assert not re.search(r"rayon|crossbeam|chessdb-exec|chessdb-conformance",tree),tree
        assert "gigachess v0.4.2" in tree,tree
        # Install both optional packages by actual registry identity.
        with cargo.open("a") as f:f.write('chessdb-exec="=0.3.0"\nchessdb-conformance="=0.3.0"\n')
        with tarfile.open(payloads["chessdb-conformance","0.3.0"]) as t:
            source=t.extractfile("chessdb-conformance-0.3.0/examples/minimal_driver.rs").read().decode()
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
        # Exercise all source contracts in the staged dependency graph,
        # including the optional exec/conformance crates.
        run("cargo","test","--locked","--workspace","--all-features",env=env)
        run("cargo","test","--locked","--workspace","--no-default-features",env=env)
        receipt["qualification"]={"archive_consumer":True,"core_only_dependency_isolation":True,"workspace_tests":True,
                                  "registry_only":True,"source":sha}
        (evidence/"receipt.json").write_text(json.dumps(receipt,indent=2)+"\n")
    finally:
        server.shutdown();server.server_close()
if __name__=="__main__": main()
