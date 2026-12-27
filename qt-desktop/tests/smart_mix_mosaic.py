#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Offline Qt smoke: 32,000 fictional metadata tracks, five silent local files,
four distinct synthetic covers, duplicate occurrence order and continuous mix grid."""
import hashlib,os,pathlib,plistlib,shutil,struct,subprocess,sys,tempfile,zlib
root=pathlib.Path(__file__).resolve().parents[2]
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def chunk(tag,data):return struct.pack(">I",len(data))+tag+data+struct.pack(">I",zlib.crc32(tag+data)&0xffffffff)
def cover(path,pixel):
    dims=struct.pack(">IIBBBBB",48,48,8,2,0,0,0)
    path.write_bytes(b"\x89PNG\r\n\x1a\n"+chunk(b"IHDR",dims)+chunk(b"IDAT",zlib.compress((b"\0"+bytes(pixel)*48)*48))+chunk(b"IEND",b""))
with tempfile.TemporaryDirectory(prefix="wapititune-smart-mosaic-") as td:
    d=pathlib.Path(td);files=[];tracks={}
    for i in range(1,32001):
        album=1 if i==5 else i
        folder=d/("Album "+str(album))
        media=folder/("Track "+str(i)+".flac")
        if i<=5:
            folder.mkdir(exist_ok=True)
            shutil.copyfile(root/"tests/fixtures/synthetic-silence.flac",media);files.append(media)
        if i<=4:
            art=folder/"cover.png";cover(art,(40*i,200-30*i,20+45*i));files.append(art)
        tracks[str(i)]={"Track ID":i,"Persistent ID":f"{i:016X}","Name":f"Fictional {i}","Artist":"Synthetic","Album":f"Album {album}","Location":media.as_uri(),"Total Time":1000}
    lists=[{"Name":"Synthetic Genius mix","Playlist Persistent ID":"A000000000000001","Genius Track ID":1,"Playlist Items":[{"Track ID":i} for i in [1,2,1,3,4,5]]}]
    for i in range(2,14):
        lists.append({"Name":f"Fictional smart {i}","Playlist Persistent ID":f"A{i:015X}","Smart Playlist":True,"Playlist Items":[{"Track ID":5}]})
    lists.append({"Name":"Ordinary native mix","Playlist Persistent ID":"A00000000000000E","Playlist Items":[{"Track ID":2}]})
    xml=d/"fixture.xml";xml.write_bytes(plistlib.dumps({"Library Persistent ID":"B000000000000001","Tracks":tracks,"Playlists":lists}));files.append(xml)
    before={p:digest(p) for p in files}
    db=d/"catalog.sqlite"
    subprocess.run([str(root/"target/debug/rockdock"),"cache-build",str(xml),str(db)],check=True,timeout=120)
    before[db]=digest(db);capture=pathlib.Path(sys.argv[1]).resolve() if len(sys.argv)>1 else d/"mosaic.png"
    config=d/"config";cache=d/"cache";config.mkdir();cache.mkdir()
    env=dict(os.environ,QT_QPA_PLATFORM="offscreen",QT_QUICK_BACKEND="software",QT_QUICK_CONTROLS_STYLE="Fusion",
        XDG_CONFIG_HOME=str(config),XDG_CACHE_HOME=str(cache),ROCKDOCK_QT_CAPTURE=str(capture),ROCKDOCK_QT_CAPTURE_MODE="smart-mix-mosaic")
    out=subprocess.run([str(root/"qt-desktop/target/debug/rockdock-qt"),str(db)],env=env,capture_output=True,text=True,timeout=45)
    print(out.stdout,out.stderr)
    assert out.returncode==0 and capture.stat().st_size>5000,out.returncode
    assert all(digest(p)==h for p,h in before.items())
    print("Actual Qt smart mix grid; 32,000 metadata records, exact source and catalogue bytes unchanged")
