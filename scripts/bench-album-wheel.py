#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Measure actual album grid wheel navigation against two native GUI builds.
6000 generated silent references and original varying geometric cover tiles.
No physical display/audio/device, personal files or network in either run.
"""
import argparse,hashlib,json,os,pathlib,plistlib,random,subprocess,tempfile,wave
from PIL import Image,ImageDraw
p=argparse.ArgumentParser();p.add_argument('cli',type=pathlib.Path);p.add_argument('baseline',type=pathlib.Path);p.add_argument('candidate',type=pathlib.Path);p.add_argument('--out',type=pathlib.Path);p.add_argument('--stress',action='store_true');a=p.parse_args()
cli=a.cli.resolve(strict=True)
with tempfile.TemporaryDirectory(prefix='wapiti-artwheel-') as td:
 w=pathlib.Path(td);music=w/'media';music.mkdir();tracks={};colors=[]
 for i in range(6000):
  d=music/f'{i:04}';d.mkdir();f=d/'track.wav'
  with wave.open(str(f),'wb') as o:o.setnchannels(1);o.setsampwidth(2);o.setframerate(8000);o.writeframes(b'\0'*1600)
  c=(16+(i%20)*11,16+((i//20)%20)*11,16+(i//400)*11);colors.append(c)
  if a.stress:
   im=Image.new('RGB',(600,600),c);im.paste(Image.frombytes('RGB',(300,300),random.Random(i).randbytes(300*300*3)),(150,150))
  else:
   im=Image.new('RGB',(192,192),c);draw=ImageDraw.Draw(im);draw.rectangle((10,10,50,50),fill=(250,250,250));draw.rectangle((132,142,182,182),fill=(2,2,2))
  im.save(d/'cover.png',compress_level=1)
  tracks[str(i+1)]={'Track ID':i+1,'Persistent ID':f'{i+1:016X}','Name':f'Silence {i:04}','Artist':'Synthetic artist','Album':f'Synthetic album {i:04}','Location':f'file:///work/media/{i:04}/track.wav','Total Time':100,'Kind':'WAV audio file'}
 (w/'library.xml').write_bytes(plistlib.dumps({'Library Persistent ID':'1234567890123456','Tracks':tracks,'Playlists':[]}));(w/'colors.json').write_text(json.dumps(colors))
 digest=lambda:hashlib.sha256(b''.join(hashlib.sha256(f.read_bytes()).digest() for f in sorted(music.rglob('*')) if f.is_file())).hexdigest();before=digest()
 box=['bwrap','--unshare-all','--die-with-parent','--new-session','--clearenv','--ro-bind','/usr','/usr','--ro-bind','/etc','/etc','--dev','/dev','--proc','/proc','--tmpfs','/tmp','--dir','/tmp/.X11-unix']
 for n in ('bin','sbin','lib','lib64'):
  q=pathlib.Path('/')/n
  if q.is_symlink():box+=['--symlink',os.readlink(q),str(q)]
  elif q.is_dir():box+=['--ro-bind',str(q),str(q)]
 box+=['--ro-bind',str(cli),'/rockdock','--bind',str(w),'/work','--ro-bind',str(music),'/work/media','--chdir','/work']
 for k,v in {'HOME':'/work','PATH':'/usr/bin:/bin','QT_QPA_PLATFORM':'xcb','QT_QUICK_BACKEND':'software','QT_QUICK_CONTROLS_STYLE':'Fusion','QT_MEDIA_BACKEND':'ffmpeg','LIBGL_ALWAYS_SOFTWARE':'1','EGL_PLATFORM':'wayland','__EGL_VENDOR_LIBRARY_FILENAMES':'/usr/share/glvnd/egl_vendor.d/50_mesa.json'}.items():box+=['--setenv',k,v]
 subprocess.run(box+['/bin/sh','-c','test ! -e /home && test ! -e /dev/snd && test ! -e /dev/bus/usb && test ! -e /run/user'],check=True)
 subprocess.run(box+['/rockdock','cache-build','/work/library.xml','/work/catalog.sqlite'],check=True,timeout=30,capture_output=True)
 (w/'mouse.py').write_text('''from Xlib import display,X
from Xlib.ext import xtest
from PIL import Image
import time,sys,json,collections,pathlib,os
label=sys.argv[1];pid=sys.argv[2];stress=sys.argv[3]=='stress';d=display.Display();root=d.screen().root
colors=set(map(tuple,json.load(open('/work/colors.json'))))
def app():
 wins=[]
 for w in root.query_tree().children:
  try:
   g=w.get_geometry();a=w.get_attributes()
   if a.map_state==X.IsViewable and g.width>700 and g.height>500:wins.append((w,g))
  except Exception:pass
 return max(wins,key=lambda v:v[1].width*v[1].height) if wins else None
for i in range(100):
 v=app()
 if v:break
 time.sleep(.2)
assert v
w,g=v;w.configure(width=1450,height=920);d.sync();time.sleep(2)
def move(x,y):
 w,g=app();t=root.translate_coords(w,0,0);xtest.fake_input(d,X.MotionNotify,x=t.x+x,y=t.y+y)
def click(x,y,b=1):
 move(x,y);xtest.fake_input(d,X.ButtonPress,b);xtest.fake_input(d,X.ButtonRelease,b);d.sync()
def wheel(b,n):
 move(850,550)
 for _ in range(n):xtest.fake_input(d,X.ButtonPress,b);xtest.fake_input(d,X.ButtonRelease,b)
 d.sync()
def metrics(name,save=False):
 w,g=app();raw=w.get_image(0,0,g.width,g.height,X.ZPixmap,0xffffffff);im=Image.frombytes('RGB',(g.width,g.height),raw.data,'raw','BGRX')
 sample=im.crop((270,170,g.width-14,g.height-30)).resize(((g.width-284)//5,(g.height-200)//5),Image.Resampling.NEAREST)
 ctr=collections.Counter(sample.getdata());paint=sum(n for c,n in ctr.items() if c in colors);tiles=sum(n>20 for c,n in ctr.items() if c in colors)
 rss=int(next(line.split()[1] for line in open('/proc/'+pid+'/status') if line.startswith('VmRSS:')))
 if save:im.save('/work/'+label+'-'+name+'.png')
 return {'painted_samples':paint,'color_tiles':tiles,'rss_kib':rss}
click(95,258);time.sleep(4);initial=metrics('initial',True);assert initial['color_tiles']>=4,initial
out={'initial':initial,'wheel':[]}
for direction in (5,4):
 for j in range(12):
  wheel(direction,7 if stress else 2);t=time.monotonic();time.sleep(.04 if stress else .05);f=metrics('state');f['elapsed_ms']=round((time.monotonic()-t)*1000);time.sleep(.07 if stress else .15);late=metrics('state');out['wheel'].append({'direction':direction,'early':f,'late':late});time.sleep(.035 if stress else .20)
# Actual scrollbar drag to far region, then idle until artwork recovers.
w,g=app();move(g.width-7,240);xtest.fake_input(d,X.ButtonPress,1);move(g.width-7,g.height-160);xtest.fake_input(d,X.ButtonRelease,1);d.sync();time.sleep(.06);out['jump_early']=metrics('jump-early',True);time.sleep(3);out['jump_settled']=metrics('jump-settled',True);assert out['jump_settled']['color_tiles']>=4
w,g=app();w.configure(width=1050,height=650);d.sync();time.sleep(2);out['resize']=metrics('resize',True);assert out['resize']['color_tiles']>=2
print(json.dumps(out),flush=True);click(g.width-28,31)
''')
 results={}
 for label,bin in [('baseline',a.baseline),('candidate',a.candidate)]:
  for n in ('config','cache','runtime','data'):(w/(label+'-'+n)).mkdir(mode=0o700)
  run=box+['--ro-bind',str(bin.resolve(strict=True)),'/rockdock-qt','--setenv','XDG_CONFIG_HOME','/work/'+label+'-config','--setenv','XDG_CACHE_HOME','/work/'+label+'-cache','--setenv','XDG_DATA_HOME','/work/'+label+'-data','--setenv','XDG_RUNTIME_DIR','/work/'+label+'-runtime','dbus-run-session','--','/bin/bash','-c','''set -eu
kwin_wayland --virtual --width 1600 --height 1000 --socket artwheel --no-lockscreen >/work/kwin.log 2>&1 & kp=$!
trap 'kill "$kp" "${xp:-}" "${app:-}" 2>/dev/null || true' EXIT
for i in $(seq 1 50); do test -S "$XDG_RUNTIME_DIR/artwheel" && break; sleep .2; done
export WAYLAND_DISPLAY=artwheel
Xwayland :86 -glamor off -ac -noreset -geometry 1600x1000 -nolisten tcp >/work/xwayland.log 2>&1 & xp=$!
for i in $(seq 1 50); do test -S /tmp/.X11-unix/X86 && break; sleep .2; done
export DISPLAY=:86
/rockdock-qt /work/catalog.sqlite >/work/qt.log 2>&1 & app=$!
python /work/mouse.py "$1" "$app" "$2"
kill "$app" 2>/dev/null || true
''','bash',label,'stress' if a.stress else 'normal']
  r=subprocess.run(run,capture_output=True,text=True,timeout=90)
  if r.returncode:print(r.stderr,(w/'qt.log').read_text());raise RuntimeError(label)
  results[label]=json.loads(r.stdout.strip().splitlines()[-1]);print(label,json.dumps(results[label]),flush=True)
 assert digest()==before
 if a.out:
  a.out.mkdir(parents=True,exist_ok=False)
  (a.out/'metrics.json').write_text(json.dumps(results,indent=2))
  for f in w.glob('*.png'):(a.out/f.name).write_bytes(f.read_bytes())
 print('6000 synthetic albums; source hashes unchanged; no physical display/audio/devices.')
