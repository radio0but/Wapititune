#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Generate Flatpak source declarations from both committed Cargo lockfiles.
Every registry archive is checksum-pinned; compilation requires no network.
"""
import json
import pathlib
import re
import tomllib

root=pathlib.Path(__file__).resolve().parents[2]
packages={}
for lock in (root/"Cargo.lock",root/"qt-desktop/Cargo.lock"):
    for p in tomllib.loads(lock.read_text())["package"]:
        src=p.get("source")
        if src is None:  # workspace and bundled itl-rs
            continue
        assert src=="registry+https://github.com/rust-lang/crates.io-index",src
        n,v,sha=p["name"],p["version"],p["checksum"]
        assert re.fullmatch(r"[A-Za-z0-9_-]+",n)
        assert re.fullmatch(r"[A-Za-z0-9.+-]+",v)
        assert re.fullmatch(r"[a-f0-9]{64}",sha)
        assert packages.setdefault((n,v),sha)==sha
sources=[]
for (n,v),sha in sorted(packages.items()):
    dest=f"cargo-vendor/{n}-{v}"
    sources.extend([
        {"type":"archive","archive-type":"tar-gzip",
         "url":f"https://static.crates.io/crates/{n}/{n}-{v}.crate",
         "sha256":sha,"dest":dest,"strip-components":1},
        {"type":"inline","contents":json.dumps({"package":sha,"files":{}}),
         "dest":dest,"dest-filename":".cargo-checksum.json"},
    ])
sources.append({"type":"inline","dest":".cargo","dest-filename":"config.toml",
                "contents":'[source.crates-io]\nreplace-with = "vendored-sources"\n[source.vendored-sources]\ndirectory = "cargo-vendor"\n[net]\noffline = true\n'})
print(json.dumps(sources,indent=2))
