#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual Qt FLAC physical text opt-in: synthetic source only, no audio/device."""
import hashlib,json,os,sqlite3,struct,subprocess,tempfile
from pathlib import Path
from smoke import ROOT,BIN
CLI=ROOT/"target/debug/rockdock"
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def raw(data):
    assert data[:4]==b"fLaC";at=4;blocks=[]
    while True:
        flag=data[at];n=int.from_bytes(data[at+1:at+4],"big");at+=4
        blocks.append((flag&127,data[at:at+n]));at+=n
        if flag&128:return blocks,data[at:]
def fixture(path):
    blocks,tail=raw((ROOT/"tests/fixtures/synthetic-silence.flac").read_bytes())
    vendor=b"Synthetic vendor exact"
    entries=[b"TITLE=Fictional before",b"ARTIST=Fictional artist",b"GENRE=Rock",b"COMMENT=Unrelated comment",b"X-CUSTOM=1",b"x-custom=2"]
    payload=struct.pack("<I",len(vendor))+vendor+struct.pack("<I",len(entries))+b"".join(struct.pack("<I",len(x))+x for x in entries)
    i=next(i for i,(k,_) in enumerate(blocks) if k==4);blocks[i]=(4,payload)
    path.write_bytes(b"fLaC"+b"".join(bytes([k|(128 if i==len(blocks)-1 else 0)])+len(p).to_bytes(3,"big")+p for i,(k,p) in enumerate(blocks))+tail)
    return vendor,entries
def run(d,db,kind):
    profile=d/("profile-"+kind);profile.mkdir();runtime=profile/"runtime";runtime.mkdir(mode=0o700); (profile/"cache").mkdir(mode=0o700); (profile/"config").mkdir(mode=0o700)
    cap=profile/"capture.png"
    env=os.environ|{"HOME":str(profile),"XDG_CONFIG_HOME":str(profile/"config"),"XDG_CACHE_HOME":str(profile/"cache"),"XDG_RUNTIME_DIR":str(runtime),"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion","ROCKDOCK_QT_CAPTURE":str(cap),"ROCKDOCK_QT_CAPTURE_MODE":"flac-file-text","ROCKDOCK_QT_FOLDER_CHOICE":json.dumps({"kind":kind})}
    result=subprocess.run([str(BIN),str(db)],env=env,capture_output=True,text=True,timeout=85)
    print(result.stdout,result.stderr);assert result.returncode==0,(kind,result.returncode)
    assert cap.stat().st_size>5000
    if kind=="local":assert "Physical file text UI: explicit opt-in" in result.stderr
def catalog(music,db):subprocess.run([str(CLI),"import-folder",str(music),str(db)],check=True,capture_output=True)
with tempfile.TemporaryDirectory(prefix="wapititune-physical-flac-ui-") as tmp:
    d=Path(tmp);music=d/"music";music.mkdir();source=music/"synthetic.flac";vendor,entries=fixture(source)
    initial=source.read_bytes();source_sha=sha(source);db=d/"legacy.sqlite";catalog(music,db);dbsha=sha(db)
    # Historical direct and imported ITL projections both get honest disabled UI.
    mgmt=d/"library";mgmt.mkdir();itl=mgmt/"Wapititune Library.itl"
    subprocess.run([str(CLI),"create-itl-experimental",str(music),str(itl)],check=True,capture_output=True)
    itlsha=sha(itl);run(d,itl,"owned-itl")
    hist=d/"historical.sqlite";subprocess.run([str(CLI),"import-itl-experimental",str(itl),str(hist)],check=True,capture_output=True)
    run(d,hist,"historical")
    assert sha(itl)==itlsha and source.read_bytes()==initial
    managed=d/"Ajouts-ITL"/"synthetic"/"Lot";managed.mkdir(parents=True);m=managed/"synthetic.flac";m.write_bytes(initial);mdb=d/"managed.sqlite";catalog(managed,mdb)
    run(d,mdb,"managed");assert m.read_bytes()==initial and list(managed.iterdir())==[m]
    aacdir=d/"aac";aacdir.mkdir();aac=aacdir/"synthetic.m4a";original_aac=(ROOT/"tests/fixtures/synthetic-silence.m4a").read_bytes();aac.write_bytes(original_aac);aacdb=d/"aac.sqlite";catalog(aacdir,aacdb)
    run(d,aacdb,"aac");assert aac.read_bytes()==original_aac and list(aacdir.iterdir())==[aac]
    assert list(music.iterdir())==[source] and sha(db)==dbsha
    run(d,db,"local")
    assert sha(db)==dbsha and sha(source)!=source_sha
    backups=[p for p in music.iterdir() if p!=source];assert len(backups)==1 and backups[0].read_bytes()==initial
    old,tail=raw(initial);new,newtail=raw(source.read_bytes())
    assert tail==newtail and [b for b in old if b[0]!=4]==[b for b in new if b[0]!=4]
    entries[0]=b"TITLE=Fictional new title";entries[2]=b"GENRE=Blues"
    expected=struct.pack("<I",len(vendor))+vendor+struct.pack("<I",len(entries))+b"".join(struct.pack("<I",len(x))+x for x in entries)
    assert next(b for k,b in new if k==4)==expected
    print("Physical FLAC Qt: verified explicit field opt-in, stale/cancel/confirmation, denied ITL/managed/AAC, exact backup and unrelated tags/audio/catalogue.")
