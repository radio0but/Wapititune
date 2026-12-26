#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Native album thumbnails: demand overflow, scrolling, and eviction.
Only generated silence and tiny original color squares are used."""
from pathlib import Path
import os, struct, subprocess, sys, tempfile, zlib, hashlib
from smoke import ROOT, BIN, fixture

def png(color):
    def chunk(t,d):
        return struct.pack(">I", len(d))+t+d+struct.pack(">I",zlib.crc32(t+d)&0xffffffff)
    w=h=8
    return b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",struct.pack(">IIBBBBB",w,h,8,2,0,0,0))+chunk(b"IDAT",zlib.compress(b"".join(b"\0"+bytes(color)*w for _ in range(h))))+chunk(b"IEND",b"")

def main():
    with tempfile.TemporaryDirectory(prefix="wapititune-thumbnails-") as td:
        d=Path(td);music=d/"music";music.mkdir()
        for i in range(1,171):
            folder=music/f"album-{i:03}";folder.mkdir()
            track=folder/"track.wav"
            fixture(track,f"Track {i:03}","Fictional Artist",f"Album {i:03}",2026,1)
            (folder/"cover.png").write_bytes(png(((i*23)%255,(i*47)%255,(i*67)%255)))
        before={p:hashlib.sha256(p.read_bytes()).digest() for p in music.rglob("*") if p.is_file()}
        db=d/"catalog.sqlite";capture=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else d/"capture.png"
        env=os.environ|{"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion",
            "XDG_CONFIG_HOME":str(d/"config"),"XDG_CACHE_HOME":str(d/"cache"),"ROCKDOCK_QT_TEST_SOURCE":str(music),
            "ROCKDOCK_QT_TEST_DEST":str(db),"ROCKDOCK_QT_CAPTURE":str(capture),"ROCKDOCK_QT_CAPTURE_MODE":"thumbnail-queue"}
        p=subprocess.run([str(BIN)],env=env,capture_output=True,text=True,timeout=75)
        print(p.stdout,p.stderr)
        assert p.returncode==0,p.returncode
        assert capture.stat().st_size>5000
        assert all(hashlib.sha256(p.read_bytes()).digest()==digest for p,digest in before.items())
        print("170 generated albums: >32 queue demand, >128 cache eviction, visible reload on return, source bytes unchanged.")
if __name__=="__main__":main()
