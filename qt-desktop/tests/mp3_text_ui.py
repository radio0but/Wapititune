#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual Qt strict MP3 file-tag review; synthetic silence only, no devices."""
import hashlib,json,os,subprocess,tempfile
from pathlib import Path
from smoke import ROOT,BIN
CLI=ROOT/"target/debug/rockdock"
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def syncbytes(n):return bytes((n>>s)&127 for s in (21,14,7,0))
def syncnum(b):
    n=0
    for x in b:n=n*128+x
    return n
def frame(major,key,payload):
    return key+(len(payload).to_bytes(4,"big") if major==3 else syncbytes(len(payload)))+b"\0\0"+payload
def raw(data):
    assert data[:3]==b"ID3";major=data[3];end=10+syncnum(data[6:10]);at=10;frames=[]
    while at<end and data[at]:
        size=int.from_bytes(data[at+4:at+8],"big") if major==3 else syncnum(data[at+4:at+8])
        frames.append(data[at:at+10+size]);at+=10+size
    assert not any(data[at:end]);return major,frames,end-at,data[end:]
def fixture(path,major):
    _,_,_,tail=raw((ROOT/"tests/fixtures/synthetic-silence.mp3").read_bytes())
    frames=[frame(major,b"TIT2",b"\0Synthetic original"),frame(major,b"PRIV",b"fictional-owner\0\x01\x02"),frame(major,b"TPE1",b"\0Fictional artist"),
            frame(major,b"TXXX",b"\0Picard custom\0Preserved"),frame(major,b"TCON",b"\0Rock"),frame(major,b"TRCK",b"\x002"),frame(major,b"TYER" if major==3 else b"TDRC",b"\x001980")]
    body=b"".join(frames)+b"\0"*41
    path.write_bytes(b"ID3"+bytes([major,0,0])+syncbytes(len(body))+body+tail)

def run(d,db,kind,format_name=""):
    profile=d/("profile-"+kind);profile.mkdir()
    for name in ("config","cache","runtime"):(profile/name).mkdir(mode=0o700)
    cap=profile/"capture.png"
    env=os.environ|{"HOME":str(profile),"XDG_CONFIG_HOME":str(profile/"config"),"XDG_CACHE_HOME":str(profile/"cache"),"XDG_RUNTIME_DIR":str(profile/"runtime"),"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion","ROCKDOCK_QT_CAPTURE":str(cap),"ROCKDOCK_QT_CAPTURE_MODE":"mp3-file-text","ROCKDOCK_QT_FOLDER_CHOICE":json.dumps({"kind":kind,"format":format_name})}
    result=subprocess.run([str(BIN),str(db)],env=env,capture_output=True,text=True,timeout=85)
    print(result.stdout,result.stderr);assert result.returncode==0,(kind,result.returncode)
    assert cap.stat().st_size>5000
    if kind=="local":assert "Physical file text UI: explicit opt-in" in result.stderr

def catalog(folder,db):
    subprocess.run([str(CLI),"import-folder",str(folder),str(db)],check=True,capture_output=True)

with tempfile.TemporaryDirectory(prefix="wapititune-physical-mp3-ui-") as tmp:
    root=Path(tmp)
    for major in (3,4):
        d=root/f"id3v2.{major}";d.mkdir();music=d/"music";music.mkdir();source=music/"synthetic.mp3"
        fixture(source,major);before=source.read_bytes();db=d/"legacy.sqlite";catalog(music,db);dbsha=sha(db)
        library=d/"library";library.mkdir();itl=library/"Wapititune Library.itl"
        subprocess.run([str(CLI),"create-itl-experimental",str(music),str(itl)],check=True,capture_output=True)
        itlsha=sha(itl);run(d,itl,"owned-itl")
        hist=d/"historical.sqlite";subprocess.run([str(CLI),"import-itl-experimental",str(itl),str(hist)],check=True,capture_output=True);run(d,hist,"historical")
        managed=d/"Ajouts-ITL"/"Lot";managed.mkdir(parents=True);m=managed/"test.mp3";m.write_bytes(before)
        mdb=d/"managed.sqlite";catalog(managed,mdb);run(d,mdb,"managed");assert list(managed.iterdir())==[m] and m.read_bytes()==before
        bad=d/"ambiguous";bad.mkdir();b=bad/"test.mp3";b.write_bytes(before+b"TAG"+bytes(125))
        bdb=d/"ambiguous.sqlite";catalog(bad,bdb);bsha=sha(bdb);run(d,bdb,"profile-refused")
        assert b.read_bytes()==before+b"TAG"+bytes(125) and sha(bdb)==bsha and list(bad.iterdir())==[b]
        assert list(music.iterdir())==[source] and source.read_bytes()==before and sha(db)==dbsha and sha(itl)==itlsha
        run(d,db,"local",f"MP3 / ID3v2.{major}")
        backups=[p for p in music.iterdir() if p!=source];assert len(backups)==1 and backups[0].read_bytes()==before and sha(db)==dbsha
        old=raw(before);new=raw(source.read_bytes());assert old[0]==new[0]==major and old[2:]==new[2:]
        changed={b"TIT2",b"TCON"};assert [x[:4] for x in old[1]]==[x[:4] for x in new[1]]
        assert [x for x in old[1] if x[:4] not in changed]==[x for x in new[1] if x[:4] not in changed]
        for x in new[1]:
            if x[:4] in changed:
                value=x[11:].decode("utf-16" if major==3 else "utf-8")
                assert value==("Fictional new title" if x[:4]==b"TIT2" else "Blues")
    print("Strict MP3 Qt: both profiles, explicit review and cancellation, exact original backup, unchanged catalogue and raw media, refused secondary tags and ITL/managed scopes.")
