#!/usr/bin/env python3
"""Fail closed before a tag can publish."""
import os
import pathlib
import re
import subprocess
import tomllib

root=pathlib.Path(__file__).resolve().parents[1]
v=tomllib.loads((root/"Cargo.toml").read_text())["package"]["version"]
tag=os.environ.get("GITHUB_REF_NAME","")
assert os.environ.get("GITHUB_REF_TYPE") == "tag"
assert re.fullmatch(r"v[0-9]+\.[0-9]+\.[0-9]+", tag)
assert tag == "v"+v, (tag,v)
subprocess.run(["git","fetch","origin","main:refs/remotes/origin/main"],check=True)
subprocess.run(["git","merge-base","--is-ancestor","HEAD","refs/remotes/origin/main"],check=True)
print("Accepted version-tag format and main ancestry:",tag)
