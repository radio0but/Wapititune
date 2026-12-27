#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual compact-player smoke with disposable synthetic silence, no audio device."""
import hashlib,os,struct,subprocess,tempfile,zlib,sys,shutil
from pathlib import Path
from smoke import ROOT,BIN,riff_chunk

def fixture(path,title):
    rate=8000
    fmt=struct.pack("<HHIIHH",1,1,rate,rate*2,2,16)
    tags=b"INFO"+riff_chunk(b"INAM",title.encode()+b"\0")+riff_chunk(b"IART",b"Fictional artist\0")+riff_chunk(b"IPRD",b"Synthetic album\0")
    body=b"WAVE"+riff_chunk(b"fmt ",fmt)+riff_chunk(b"LIST",tags)+riff_chunk(b"data",b"\0"*(rate*2*30))
    path.write_bytes(b"RIFF"+struct.pack("<I",len(body))+body)
def png():
    def chunk(name,body):return struct.pack(">I",len(body))+name+body+struct.pack(">I",zlib.crc32(name+body)&0xffffffff)
    return b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",struct.pack(">IIBBBBB",1,1,8,2,0,0,0))+chunk(b"IDAT",zlib.compress(b"\0\x12\x78\xf0"))+chunk(b"IEND",b"")
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
with tempfile.TemporaryDirectory(prefix="wapititune-compact-player-") as tmp:
    d=Path(tmp);music=d/"music";music.mkdir();runtime=d/"runtime";runtime.mkdir(mode=0o700)
    a=music/"a.wav";b=music/"b.wav";fixture(a,"Fictional A");fixture(b,"Fictional B");(music/"cover.png").write_bytes(png())
    before={p:sha(p) for p in (a,b)}
    catalog=d/"catalog.sqlite"
    subprocess.run([str(ROOT/"target/debug/rockdock"),"import-folder",str(music),str(catalog)],check=True,capture_output=True)
    cap=d/"mini.png"
    env=os.environ|{"HOME":str(d),"XDG_CONFIG_HOME":str(d/"config"),"XDG_CACHE_HOME":str(d/"cache"),"XDG_RUNTIME_DIR":str(runtime),"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion","ROCKDOCK_QT_CAPTURE":str(cap),"ROCKDOCK_QT_CAPTURE_MODE":"mini-player"}
    result=subprocess.run([str(BIN),str(catalog)],env=env,capture_output=True,text=True,timeout=55)
    print(result.stdout,result.stderr)
    assert result.returncode==0,result.returncode
    assert "Artwork mini-player, previous/next, playing/paused, queue preservation, modal block, hidden menu shortcut and maximized restore verified" in result.stderr
    assert cap.stat().st_size>1000
    w,h=struct.unpack(">II",cap.read_bytes()[16:24])
    assert 220<=w<=320 and 220<=h<=320 and abs(w-h)<=4,(w,h)
    assert all(sha(p)==digest for p,digest in before.items())
    if len(sys.argv)>1: shutil.copy2(cap,sys.argv[1])
    print("Compact screenshot dimensions",w,h,"; source audio intact.")
