#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual isolated central playlist overview, all typed groups and two layouts.
No personal media, physical sound/device/display or network.
"""
import argparse,hashlib,json,os,pathlib,plistlib,subprocess,tempfile,wave
from PIL import Image,ImageDraw
p=argparse.ArgumentParser();p.add_argument('cli',type=pathlib.Path);p.add_argument('qt',type=pathlib.Path);p.add_argument('--capture',type=pathlib.Path);a=p.parse_args()
with tempfile.TemporaryDirectory(prefix='wapititune-central-cover-') as td:
 w=pathlib.Path(td);music=w/'media';music.mkdir();tracks={}
 for n in ('runtime','cache','config','data'):(w/n).mkdir(mode=0o700)
 colors={}
 for album in range(8000):
  if album<12:
   folder=music/f'{album:05}';folder.mkdir();color=[(245,45,55),(42,220,86),(50,100,245),(240,135,30),(215,60,225),(25,220,220),(240,225,45)][album%7];colors[album]=color;im=Image.new('RGB',(192,192),color);draw=ImageDraw.Draw(im);draw.ellipse((48,23,145,120),outline=(245,245,245),width=5);draw.rectangle((56,132,136,144),fill=(245,245,245));draw.text((56,151),f'ALBUM {album:04}',fill=(0,0,0));im.save(folder/'cover.png')
   with wave.open(str(folder/'silence.wav'),'wb') as f:f.setnchannels(1);f.setsampwidth(2);f.setframerate(8000);f.writeframes(b'\0'*1600)
  for i in range(4):
   ident=album*4+i+1;tracks[str(ident)]={'Track ID':ident,'Persistent ID':f'{ident:016X}','Name':f'Fictional track {ident:05}','Artist':f'Synthetic Artist {album%120:03}','Album':f'Album {album:05}','Year':1980 if album<6 else 1981 if album<18 else 2000+album%20,'Track Number':i+1,'Kind':'WAV audio file','Location':f'file:///work/media/{album:05}/silence.wav','Total Time':100}
 playlists=[{'Name':'Mix Genius (synthétique)','Genius Track ID':1,'Playlist Persistent ID':'0000000000000001','Playlist Items':[{'Track ID':i} for i in (1,5,9,13)]},{'Name':'Liste intelligente (historique)','Smart Playlist':True,'Playlist Persistent ID':'0000000000000002','Playlist Items':[{'Track ID':i} for i in (17,21,25,29)]},{'Name':'Liste ordinaire - Exemple','Playlist Persistent ID':'0000000000000003','Playlist Items':[{'Track ID':i} for i in (1,9,17,25)]},{'Name':'Dossier - Exemple','Folder':True,'Playlist Persistent ID':'1111111111111111'},{'Name':'Liste dans le dossier','Parent Persistent ID':'1111111111111111','Playlist Persistent ID':'0000000000000004','Playlist Items':[{'Track ID':i} for i in (5,13,21,29)]}]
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
 (w/'config/rockdock').mkdir();(w/'config/rockdock/settings.json').write_text(json.dumps({'version':1}))
 (w/'mouse.py').write_text("""from Xlib import display,X,XK
from Xlib.ext import xtest
from PIL import Image
import time,sys
D=display.Display();root=D.screen().root
for i in range(100):
 wins=[]
 for w in root.query_tree().children:
  try:
   g=w.get_geometry();a=w.get_attributes()
   if a.map_state==X.IsViewable and g.width>700 and g.height>500:wins.append((w,g))
  except Exception:pass
 if wins:break
 time.sleep(.2)
assert wins
w,g=max(wins,key=lambda v:v[1].width*v[1].height);w.configure(width=1450,height=920);D.sync();time.sleep(2)
def click(x,y):
 t=root.translate_coords(w,0,0);xtest.fake_input(D,X.MotionNotify,x=t.x+x,y=t.y+y);xtest.fake_input(D,X.ButtonPress,1);xtest.fake_input(D,X.ButtonRelease,1);D.sync()
def shot(name):
 g=w.get_geometry();raw=w.get_image(0,0,g.width,g.height,X.ZPixmap,0xffffffff);Image.frombytes('RGB',(g.width,g.height),raw.data,'raw','BGRX').save('/work/'+name+'.png')
def key(name):
 k=D.keysym_to_keycode(XK.string_to_keysym(name));xtest.fake_input(D,X.KeyPress,k);xtest.fake_input(D,X.KeyRelease,k);D.sync()
click(95,438);time.sleep(5);shot('flow');click(1428,158);time.sleep(4);shot('list');print('virtual central playlist views captured',flush=True)
""")
 capture=w/'flow.png';run=box+['--setenv','QT_QPA_PLATFORM','xcb','--setenv','LIBGL_ALWAYS_SOFTWARE','1','--setenv','EGL_PLATFORM','wayland','--setenv','__EGL_VENDOR_LIBRARY_FILENAMES','/usr/share/glvnd/egl_vendor.d/50_mesa.json','--dir','/tmp/.X11-unix','dbus-run-session','--','/bin/bash','-c',"""set -eu
kwin_wayland --virtual --width 1600 --height 1000 --socket flow-covers --no-lockscreen >/work/kwin.log 2>&1 & kp=$!
trap 'kill "$kp" "${xp:-}" "${app:-}" 2>/dev/null || true' EXIT
for i in $(seq 1 50); do test -S "$XDG_RUNTIME_DIR/flow-covers" && break; sleep .2; done
export WAYLAND_DISPLAY=flow-covers
Xwayland :86 -glamor off -ac -noreset -geometry 1600x1000 -nolisten tcp >/work/xwayland.log 2>&1 & xp=$!
for i in $(seq 1 50); do test -S /tmp/.X11-unix/X86 && break; sleep .2; done
export DISPLAY=:86
/rockdock-qt /work/catalog.sqlite >/work/qt.log 2>&1 & app=$!
python /work/mouse.py
kill -0 "$app"
"""]
 r=subprocess.run(run,capture_output=True,text=True,timeout=60);print(r.stdout,r.stderr,(w/'qt.log').read_text());assert r.returncode==0,r.returncode
 if a.capture:
  with a.capture.open('xb') as f:f.write(capture.read_bytes())
  with a.capture.with_name(a.capture.stem+'-list.png').open('xb') as f:f.write((w/'list.png').read_bytes())
 assert capture.stat().st_size>5000
 im=Image.open(capture).convert('RGB');from collections import Counter
 pixels=Counter(im.crop((225,220,im.width-2,850)).get_flattened_data());counts={str(c):sum(v for rgb,v in pixels.items() if all(abs(x-y)<=2 for x,y in zip(rgb,c))) for c in set(colors.values())}
 print('Observed exact original synthetic mosaic cover RGB pixels',counts)
 assert sum(v>=1000 for v in counts.values())>=5,counts
 list_image=Image.open(w/'list.png').convert('RGB');lp=Counter(list_image.crop((225,220,list_image.width-2,850)).get_flattened_data());assert sum(sum(n for rgb,n in lp.items() if all(abs(x-y)<=2 for x,y in zip(rgb,c)))>=50 for c in set(colors.values()))>=5
 assert h(xml)==before and h(catalog)==original_catalog and all(h(f)==v for f,v in original.items())
 print('Central playlist grid and list actual distinct synthetic album colors, sources unchanged.')
