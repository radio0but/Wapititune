#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Use the exact synthetic iTunes oracle clone; four local cache files.
An actual isolated virtual Xwayland window is resized, then Albums is clicked.
No personal media, physical devices/audio/desktop or network. No source writes.
"""
import argparse, collections, hashlib, json, os, pathlib, shutil, subprocess, tempfile
from PIL import Image
p=argparse.ArgumentParser()
p.add_argument('cli',type=pathlib.Path);p.add_argument('qt',type=pathlib.Path)
p.add_argument('synthetic_fixture',type=pathlib.Path)
p.add_argument('--capture',type=pathlib.Path)
a=p.parse_args()
cli=a.cli.resolve(strict=True);qt=a.qt.resolve(strict=True);fixture=a.synthetic_fixture.resolve(strict=True)
with tempfile.TemporaryDirectory(prefix='wapititune-cache-only-gui-') as td:
    w=pathlib.Path(td);(w/'runtime').mkdir(mode=0o700);(w/'cache').mkdir(mode=0o700);target=w/'fixture';target.mkdir()
    # This harness takes the known synthetic artifact only: explicit file names
    # and exact PIDs, no recursive import of an arbitrary collection.
    shutil.copyfile(fixture/'iTunes Library.itl',target/'iTunes Library.itl')
    (target/'bare').mkdir()
    for name in ('red','green','blue','asym'):
        shutil.copyfile(fixture/'bare'/f'{name}.mp3', target/'bare'/f'{name}.mp3')
    library='81FE878967708A79'
    for track in ('AFEEAA0FFC09FEB4','18F90BC4FDD9C011','B273384530DA7AE3','E131148007C09305'):
        n=int(track,16)
        rel=pathlib.Path('Album Artwork','Cache',library,*(f'{(n>>i)&15:02}' for i in (0,4,8)),f'{library}-{track}.itc2')
        (target/rel).parent.mkdir(parents=True,exist_ok=True)
        shutil.copyfile(fixture/rel,target/rel)
    def hashes():
        return {str(f.relative_to(target)):hashlib.sha256(f.read_bytes()).hexdigest() for f in target.rglob('*') if f.is_file()}
    before=hashes();assert len(before)==9
    box=['bwrap','--unshare-all','--die-with-parent','--new-session','--clearenv','--ro-bind','/usr','/usr','--ro-bind','/etc','/etc','--dev','/dev','--proc','/proc','--tmpfs','/tmp']
    for n in ('bin','sbin','lib','lib64'):
        q=pathlib.Path('/')/n
        if q.is_symlink():box+=['--symlink',os.readlink(q),str(q)]
        elif q.is_dir():box+=['--ro-bind',str(q),str(q)]
    box+=['--ro-bind',str(cli),'/rockdock','--ro-bind',str(qt),'/rockdock-qt','--bind',str(w),'/work',
          '--ro-bind',str(target),'/work/fixture','--chdir','/work']
    for k,v in {'HOME':'/work','PATH':'/usr/bin:/bin','XDG_CONFIG_HOME':'/work/config','XDG_CACHE_HOME':'/work/cache','XDG_DATA_HOME':'/work/data','XDG_RUNTIME_DIR':'/work/runtime','QT_QPA_PLATFORM':'offscreen','QT_QUICK_BACKEND':'software','QT_QUICK_CONTROLS_STYLE':'Fusion','QT_MEDIA_BACKEND':'ffmpeg'}.items():box+=['--setenv',k,v]
    subprocess.run(box+['/bin/sh','-c','test ! -e /home && test ! -e /dev/snd && test ! -e /dev/bus/usb && test ! -e /run/user'],check=True)
    index=subprocess.run(box+['/rockdock','direct-itl','/work/fixture/iTunes Library.itl','/work/private-index','--map','Z:/lab/media=/work/fixture/bare'],capture_output=True,text=True,check=True,timeout=30)
    cat=json.loads(index.stdout)['catalog']
    (w/'mouse.py').write_text("""
from Xlib import display,X
from Xlib.ext import xtest
from PIL import Image
import time
d=display.Display();root=d.screen().root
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
 time.sleep(.3)
assert v is not None
w,g=v;w.configure(width=1450,height=920);d.sync();time.sleep(8)
def shot(name):
 w,g=app();raw=w.get_image(0,0,g.width,g.height,X.ZPixmap,0xffffffff)
 Image.frombytes("RGB",(g.width,g.height),raw.data,"raw","BGRX").save("/work/"+name+".png")
 print(name,g.width,g.height,w.get_wm_name(),flush=True)
shot("startup")
# Actual pointer on Albums after checking initial left navigation geometry.
w,g=app();t=root.translate_coords(w,0,0)
xtest.fake_input(d,X.MotionNotify,x=t.x+95,y=t.y+258);xtest.fake_input(d,X.ButtonPress,1);xtest.fake_input(d,X.ButtonRelease,1);d.sync();time.sleep(10)
shot("cache-grid")
# Close the actual app via its custom titlebar, then shell verifies exit.
w,g=app();t=root.translate_coords(w,0,0)
xtest.fake_input(d,X.MotionNotify,x=t.x+g.width-28,y=t.y+31);xtest.fake_input(d,X.ButtonPress,1);xtest.fake_input(d,X.ButtonRelease,1);d.sync()
""")
    run=box+['--setenv','QT_QPA_PLATFORM','xcb','--setenv','LIBGL_ALWAYS_SOFTWARE','1','--setenv','EGL_PLATFORM','wayland','--setenv','__EGL_VENDOR_LIBRARY_FILENAMES','/usr/share/glvnd/egl_vendor.d/50_mesa.json','--dir','/tmp/.X11-unix','dbus-run-session','--','/bin/bash','-c',"""set -eu
kwin_wayland --virtual --width 1600 --height 1000 --socket wayland-cache-grid --no-lockscreen >/work/kwin.log 2>&1 & kp=$!
trap 'kill "$kp" "${xp:-}" "${app:-}" 2>/dev/null || true' EXIT
for i in $(seq 1 50); do test -S "$XDG_RUNTIME_DIR/wayland-cache-grid" && break; sleep .2; done
export WAYLAND_DISPLAY=wayland-cache-grid
Xwayland :86 -glamor off -ac -noreset -geometry 1600x1000 -nolisten tcp >/work/xwayland.log 2>&1 & xp=$!
for i in $(seq 1 50); do test -S /tmp/.X11-unix/X86 && break; sleep .2; done
export DISPLAY=:86
/rockdock-qt "$1" >/work/qt.log 2>&1 & app=$!
python /work/mouse.py
wait "$app"
""",'bash',cat]
    result=subprocess.run(run,capture_output=True,text=True,timeout=60)
    for log in ('qt.log','xwayland.log','kwin.log'):
        if (w/log).exists():print(log,(w/log).read_text())
    print('Qt return',result.returncode);print(result.stdout);print(result.stderr)
    assert result.returncode==0 and (w/'cache-grid.png').is_file()
    image=Image.open(w/'cache-grid.png').convert('RGB')
    colors=collections.Counter(image.get_flattened_data() if hasattr(image,"get_flattened_data") else image.getdata())
    counts={key:sum(n for pixel,n in colors.items() if all(abs(x-y)<=3 for x,y in zip(pixel,expected))) for key,expected in [('red',(201,30,20)),('green',(30,190,20)),('blue',(31,20,210)),('cyan',(21,180,220)),('yellow',(201,180,11))]}
    print('Observed distinct cache-only color pixels',counts)
    assert min(counts.values())>=1000, 'Expected all four recovered album tiles; not just decoder return'
    assert before==hashes(), 'Synthetic fixture changed despite read-only mount'
    if a.capture:
        with a.capture.open('xb') as f:f.write((w/'cache-grid.png').read_bytes())
    print('WAPITITUNE_LEGACY_CACHE_GRID_OK — actual grid distinct artwork, source hashes unchanged, no physical audio/devices.')
