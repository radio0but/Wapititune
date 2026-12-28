#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Prepare local and publication manifests for one exact committed source.
No upload, install, tag, or repository creation; generated files are staged
outside the checkout. The public manifest is a draft until the exact source
archive is published and the English UI, screenshots and runtime are validated.
The download manifest is for our own distribution, not a Flathub submission.
"""
import argparse, hashlib, json, pathlib, re, subprocess, tarfile, tomllib
ROOT=pathlib.Path(__file__).resolve().parents[2]
def git(*args):
    return subprocess.check_output(["git","-C",str(ROOT),*args])
p=argparse.ArgumentParser(description=__doc__)
p.add_argument("destination",type=pathlib.Path)
p.add_argument("--commit",default="HEAD")
a=p.parse_args()
commit=git("rev-parse","--verify",a.commit+"^{commit}").decode().strip()
version=tomllib.loads(git("show",f"{commit}:Cargo.toml").decode())["package"]["version"]
assert re.fullmatch(r"[0-9]+\.[0-9]+\.[0-9]+(?:-[A-Za-z0-9.]+)?",version)
dest=a.destination.resolve();dest.mkdir(parents=True,exist_ok=False)
name=f"wapititune-{version}-source.tar.gz";archive=dest/name
archive.write_bytes(git("archive","--format=tar.gz",f"--prefix=wapititune-{version}/",commit))
# Git archive only, no untracked library, caches, keys or loose music.
with tarfile.open(archive,"r:gz") as tar:
    for x in tar.getmembers():
        assert x.isfile() or x.isdir(),x.name
        parts=pathlib.PurePosixPath(x.name).parts
        assert not any(v in {".git","target","__pycache__",".env"} for v in parts),x.name
        assert not any(v.lower().endswith((".itl",".sqlite",".db",".pem",".key")) for v in parts),x.name
        if x.isfile() and pathlib.PurePosixPath(x.name).suffix in {".rs",".qml",".md",".json",".toml",".py",".sh",".xml",".ts",".h",".cpp",".desktop",".svg",".qrc",".lock"}:
            data=tar.extractfile(x).read()
            assert b"/home/"+b"uldarik/" not in data,x.name
            assert b"radio0but"+b"@gmail.com" not in data,x.name
sha=hashlib.sha256(archive.read_bytes()).hexdigest()
path="packaging/flatpak/io.github.radio0but.Wapititune.json"
base=json.loads(git("show",f"{commit}:{path}"))
srcs=git("show",f"{commit}:packaging/flatpak/cargo-sources.json")
(dest/"cargo-sources.json").write_bytes(srcs)
for local in (True,False):
    m=json.loads(json.dumps(base))
    source={"type":"archive","sha256":sha,"strip-components":1}
    if local:
        source["path"]=name
    else:
        source["url"]=f"https://github.com/radio0but/Wapititune/releases/download/v{version}/{name}"
    m["modules"][-1]["sources"][0]=source
    out=dest/("io.github.radio0but.Wapititune.json" if local else "independent-download-manifest.json")
    out.write_text(json.dumps(m,indent=2)+"\n")
aur=dest/"aur";aur.mkdir()
recipe=git("show",f"{commit}:packaging/aur/PKGBUILD.in").decode()
pkgver=version.replace("-alpha.","alpha").replace("-beta.","beta").replace("-rc.","rc")
assert "-" not in pkgver
(aur/"PKGBUILD").write_text(recipe.replace("@PKGVER@",pkgver).replace("@VERSION@",version).replace("@SHA256@",sha))
(dest/"SHA256SUMS").write_text(f"{sha}  {name}\n")
(dest/"PROVENANCE.json").write_text(json.dumps({"commit":commit,"version":version,"source_sha256":sha,"status":"unpublished candidate"},indent=2)+"\n")
print(f"{dest}: source {commit}, SHA256 {sha}")
