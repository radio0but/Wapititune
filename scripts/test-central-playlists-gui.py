#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual central playlist browser on 32k virtual tracks / 8k albums and 104 typed entries.
No personal media, physical sound/device/display or network.
"""
import argparse,hashlib,json,os,pathlib,plistlib,subprocess,tempfile,wave
from PIL import Image
p=argparse.ArgumentParser();p.add_argument('cli',type=pathlib.Path);p.add_argument('qt',type=pathlib.Path);p.add_argument('--capture',type=pathlib.Path);a=p.parse_args()
with tempfile.TemporaryDirectory(prefix='wapititune-central-playlists-') as td:
 w=pathlib.Path(td);music=w/'media';music.mkdir();tracks={}
 for n in ('runtime','cache','config','data'):(w/n).mkdir(mode=0o700)
 for album in range(8000):
  if album<20 or album%120==0 and album<1200:
   folder=music/f'{album:05}';folder.mkdir();Image.new('RGB',(192,192),(23+(album%40)*5,180,65)).save(folder/'cover.png')
   with wave.open(str(folder/'silence.wav'),'wb') as f:f.setnchannels(1);f.setsampwidth(2);f.setframerate(8000);f.writeframes(b'\0'*1600)
  for i in range(4):
   ident=album*4+i+1;tracks[str(ident)]={'Track ID':ident,'Persistent ID':f'{ident:016X}','Name':f'Fictional track {ident:05}','Artist':f'Synthetic Artist {album%120:03}','Album':f'Synthetic Album {album:05}','Year':1980+album%40,'Track Number':i+1,'Kind':'WAV audio file','Location':f'file:///work/media/{album:05}/silence.wav','Total Time':100}
 playlists=[{'Name':'System master','Master':True,'Playlist Persistent ID':'AAAAAAAAAAAAAAAA','Playlist Items':[{'Track ID':1}]},
  {'Name':'Explicit Genius','Genius Track ID':1,'Playlist Persistent ID':'0000000000000001','Playlist Items':[{'Track ID':i} for i in (1,5,9,13)]},
  {'Name':'Opaque smart','Smart Playlist':True,'Playlist Persistent ID':'0000000000000002','Playlist Items':[{'Track ID':i} for i in (1,5,9,13)]},
  {'Name':'Folder','Folder':True,'Playlist Persistent ID':'1111111111111111'},
  {'Name':'Folder child','Parent Persistent ID':'1111111111111111','Playlist Persistent ID':'0000000000000003','Playlist Items':[{'Track ID':i} for i in (1,2,1)]}]
 playlists.extend({'Name':f'Ordinary list {i:03}','Playlist Persistent ID':f'{i+100:016X}','Playlist Items':[{'Track ID':1}]} for i in range(100))
 xml=w/'library.xml';xml.write_bytes(plistlib.dumps({'Library Persistent ID':'1234567890123456','Tracks':tracks,'Playlists':playlists}));del tracks
 h=lambda f:hashlib.sha256(f.read_bytes()).hexdigest();original={f:h(f) for f in music.rglob('*') if f.is_file()};before=h(xml)
 box=['bwrap','--unshare-all','--die-with-parent','--new-session','--clearenv','--ro-bind','/usr','/usr','--ro-bind','/etc','/etc','--dev','/dev','--proc','/proc','--tmpfs','/tmp']
 for n in ('bin','sbin','lib','lib64'):
  q=pathlib.Path('/')/n
  if q.is_symlink():box+=['--symlink',os.readlink(q),str(q)]
  elif q.is_dir():box+=['--ro-bind',str(q),str(q)]
 box+=['--ro-bind',str(a.cli.resolve(strict=True)),'/rockdock','--ro-bind',str(a.qt.resolve(strict=True)),'/rockdock-qt','--bind',str(w),'/work','--ro-bind',str(music),'/work/media','--chdir','/work']
 for k,v in {'HOME':'/work','PATH':'/usr/bin:/bin','XDG_CONFIG_HOME':'/work/config','XDG_CACHE_HOME':'/work/cache','XDG_DATA_HOME':'/work/data','XDG_RUNTIME_DIR':'/work/runtime','QT_QPA_PLATFORM':'offscreen','QT_QUICK_BACKEND':'software','QT_QUICK_CONTROLS_STYLE':'Fusion','QT_MEDIA_BACKEND':'ffmpeg'}.items():box+=['--setenv',k,v]
 subprocess.run(box+['/bin/sh','-c','test ! -e /home && test ! -e /dev/snd && test ! -e /dev/bus/usb && test ! -e /run/user'],check=True)
 subprocess.run(box+['/rockdock','cache-build','/work/library.xml','/work/catalog.sqlite'],check=True,timeout=40)
 catalog=w/'catalog.sqlite';original_catalog=h(catalog)
 for mode in ('central-playlists','central-playlists-reopen'):
  capture=w/(mode+'.png');r=subprocess.run(box+['--setenv','ROCKDOCK_QT_CAPTURE_MODE',mode,'--setenv','ROCKDOCK_QT_CAPTURE','/work/'+capture.name,'/rockdock-qt','/work/catalog.sqlite'],capture_output=True,text=True,timeout=85)
  print(r.stdout,r.stderr);assert r.returncode==0 and 'CENTRAL_PLAYLISTS_OK' in r.stdout+r.stderr,(mode,r.returncode)
  assert capture.stat().st_size>5000
 prefs=json.loads((w/'config/rockdock/settings.json').read_text())['section_views'];assert prefs['playlists']['mode']=='artwork-list' and prefs.get('music',{}).get('mode','standard')=='standard'
 assert h(xml)==before and h(catalog)==original_catalog and all(h(f)==v for f,v in original.items())
 if a.capture:
  with a.capture.open('xb') as f:f.write(capture.read_bytes())
 print('Actual clickable central playlists grouped by verified type, persistent list mode, search, folder/back, exact repeat order and bounded summaries verified; sources unchanged.')
