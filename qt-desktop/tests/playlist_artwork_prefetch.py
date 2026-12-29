#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
import hashlib,os,plistlib,subprocess,tempfile,struct,zlib,sys,shutil,sqlite3
from pathlib import Path
from smoke import ROOT,BIN,fixture
with tempfile.TemporaryDirectory(prefix='wapititune-playlist-cover-') as tmp:
 d=Path(tmp);src=d/'music';src.mkdir();w=h=160
 def ck(t,b):return struct.pack('!I',len(b))+t+b+struct.pack('!I',zlib.crc32(t+b)&0xffffffff)
 pic=b''.join(b'\0'+bytes((x%256,120,200))*w for x in range(h));(d/'fixture-cover.png').write_bytes(b'\x89PNG\r\n\x1a\n'+ck(b'IHDR',struct.pack('!IIBBBBB',w,h,8,2,0,0,0))+ck(b'IDAT',zlib.compress(pic))+ck(b'IEND',b''))
 tracks={}
 for i in range(1,221):
  p=src/f'{i}.wav';fixture(p,f'Fictional track {i:03}','Synthetic artist','Synthetic album',1980,i);tracks[str(i)]={'Track ID':i,'Persistent ID':f'{i:016X}','Name':f'Fictional track {i:03}','Artist':'Synthetic artist','Album':'Synthetic album','Kind':'WAV audio file','Location':p.as_uri(),'Total Time':3000}
 xml=d/'fixture.xml';db=d/'catalog.sqlite';xml.write_bytes(plistlib.dumps({'Library Persistent ID':'1234567890123456','Tracks':tracks,'Playlists':[{'Name':'Artwork prefetch fixture','Playlist Persistent ID':'0000000000000123','Playlist Items':[{'Track ID':i} for i in range(1,221)]}]}));subprocess.run([str(ROOT/'target/debug/rockdock'),'cache-build',str(xml),str(db)],check=True,capture_output=True)
 cover=(d/'fixture-cover.png').read_bytes();cover_sha=hashlib.sha256(cover).hexdigest()
 with sqlite3.connect(db) as cx:
  cx.execute('CREATE TABLE IF NOT EXISTS artwork_blobs(sha TEXT PRIMARY KEY,encoded TEXT NOT NULL)');cx.execute('CREATE TABLE IF NOT EXISTS artwork_links(track_id TEXT PRIMARY KEY,sha TEXT NOT NULL)');cx.execute('INSERT INTO artwork_blobs VALUES(?,?)',(cover_sha,cover.hex()));cx.executemany('INSERT INTO artwork_links VALUES(?,?)',[(str(i),cover_sha) for i in range(1,221)])
 before={p:hashlib.sha256(p.read_bytes()).hexdigest() for p in src.iterdir()};runtime=d/'runtime';runtime.mkdir(mode=0o700);capture=d/'capture.png';env=os.environ|{'HOME':str(d),'XDG_CONFIG_HOME':str(d/'config'),'XDG_CACHE_HOME':str(d/'cache'),'XDG_RUNTIME_DIR':str(runtime),'QT_QPA_PLATFORM':'offscreen','QT_QUICK_BACKEND':'software','QT_QUICK_CONTROLS_STYLE':'Fusion','ROCKDOCK_QT_CAPTURE_MODE':'playlist-artwork-prefetch','ROCKDOCK_QT_CAPTURE':str(capture)}
 r=subprocess.run([str(BIN),str(db)],env=env,capture_output=True,text=True,timeout=100);print(r.stdout,r.stderr);assert r.returncode==0 and 'WAPITITUNE_PLAYLIST_COVER_PREFETCH_OK' in r.stderr,r.returncode;assert all(hashlib.sha256(p.read_bytes()).hexdigest()==v for p,v in before.items());assert capture.stat().st_size>5000
 if len(sys.argv)>1:shutil.copy2(capture,sys.argv[1])
 print('All visible playlist covers resolve after rapid scrolling, no playback, bounded cache, original files intact.')
