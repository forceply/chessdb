"""Prepare disposable native consumers; retain actual CBVault adoption."""
from pathlib import Path
import json
import subprocess
import sys
import tomllib

kind, path = sys.argv[1:]
repo = Path(path).resolve()
root = Path(__file__).resolve().parents[1]
manifest = repo / "Cargo.toml"
s = manifest.read_text()
names = {"chessdb": root, "chessdb-exec": root / "crates/chessdb-exec",
         "chessdb-conformance": root / "crates/chessdb-conformance"}
if kind == "cbvault":
    # Replace only the existing three exact annotation-only dependency pins.
    for name, target in names.items():
        old = name + ' = { git = "https://github.com/forceply/chessdb", rev = "ef232632366015ea5b7051640f2d91eb446d2b6e" }'
        assert s.count(old) == 1, name
        s = s.replace(old, name + " = { path = " + json.dumps(str(target)) + " }")
    assert "move_quality_nag" in (repo/"crates/cbvault-cli/src/annotations.rs").read_text()
    assert "shared_golden_annotation_query_pages_native" in (repo/"crates/cbvault/tests/query_annotations_shared.rs").read_text()
elif kind == "plybyte":
    assert "[patch.crates-io]" not in s
    s += "\n[patch.crates-io]\n" + "".join(n+" = { path = "+json.dumps(str(p))+" }\n" for n,p in names.items())
    subprocess.run([sys.executable, str(root/"ci/shared-annotation-consumer-patch.py"), kind, str(repo)],check=True)
    p = repo/"crates/plybyte/Cargo.toml"
    text=p.read_text()
    assert text.count("[dev-dependencies]")==1
    p.write_text(text.replace("[dev-dependencies]", '[dev-dependencies]\nchessdb-conformance = "=0.4.0"'))
    p=repo/"crates/plybyte/tests/canonical_native.rs"
    p.write_text(p.read_text()+"\n"+(root/"ci/golden-annotation-plybyte.rs").read_text())
else:
    raise ValueError(kind)
tomllib.loads(s)
manifest.write_text(s)
