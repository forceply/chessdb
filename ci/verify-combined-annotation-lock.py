"""Verify exactly the accepted common checkout and unchanged registry inputs."""
import json
from pathlib import Path
import sys
import tomllib

old, new, meta = map(Path, sys.argv[1:])
root=Path(__file__).resolve().parents[1]
shared={"chessdb","chessdb-exec","chessdb-conformance"}
def registry(path):
    rows=tomllib.loads(path.read_text())["package"]
    return sorted((p["name"],p["version"],p.get("source",""),p.get("checksum",""))
                  for p in rows if p["name"] not in shared)
assert registry(old)==registry(new), "unrelated package source/version/checksum drift"
rows=tomllib.loads(new.read_text())["package"]
g=[p for p in rows if p["name"]=="gigachess"]
assert len(g)==1 and g[0]["version"]=="0.5.1" and g[0]["source"]=="registry+https://github.com/rust-lang/crates.io-index"
assert g[0]["checksum"]=="22c969da2e614fc4d78290ac210ccd406aa9c7d739896bdca9e9d16819118c5c"
packages=json.loads(meta.read_text())["packages"]
for name,path in {"chessdb":root,"chessdb-exec":root/"crates/chessdb-exec","chessdb-conformance":root/"crates/chessdb-conformance"}.items():
    p=[p for p in packages if p["name"]==name]
    assert len(p)==1 and p[0]["version"]=="0.4.0" and p[0]["source"] is None
    assert Path(p[0]["manifest_path"]).resolve()==path/"Cargo.toml"
print("Exact combined common identity; registry inputs unchanged")
