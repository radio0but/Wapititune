#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Native GUI smoke: only synthetic local media; offscreen, muted, no USB or network.
Run with paths to newly integrated CLI and Qt executable. Optional --capture
copies the test-only screenshot outside the temporary directory.
"""
import argparse, hashlib, os, pathlib, plistlib, shutil, subprocess, tempfile
p=argparse.ArgumentParser()
p.add_argument('cli',type=pathlib.Path)
p.add_argument('qt',type=pathlib.Path)
p.add_argument('--capture',type=pathlib.Path)
p.add_argument('--virtual-wayland',action='store_true',help='Require rendered blue video pixels in isolated virtual compositor using software OpenGL')
a=p.parse_args()
cli=a.cli.resolve(strict=True); qt=a.qt.resolve(strict=True)
with tempfile.TemporaryDirectory(prefix='wapititune-media-gui-') as td:
    w=pathlib.Path(td);(w/'runtime').mkdir(mode=0o700)
    def ffmpeg(*args): subprocess.run(['/usr/bin/ffmpeg','-nostdin','-loglevel','error','-threads','1',*args],check=True)
    ffmpeg('-f','lavfi','-i','color=c=blue:s=160x96:r=10','-t','3','-an','-c:v','libx264','-threads','1',str(w/'fixture.mp4'))
    ffmpeg('-f','lavfi','-i','anullsrc=channel_layout=stereo:sample_rate=44100','-t','3','-c:a','aac',str(w/'fixture.m4b'))
    (w/'fixture.pdf').write_bytes(b'%PDF-1.4\n% fixture signature only: external reader deliberately not launched\n')
    rows={}
    for id,name,flags in [(1,'fixture.mp4',{'Movie':True,'Video':True}),(2,'fixture.m4b',{'Audiobook':True}),(3,'fixture.pdf',{'Book':True})]:
        rows[str(id)]={'Track ID':id,'Persistent ID':f'{id:016X}','Name':f'Fictional {name}','Location':f'file:///work/{name}',**flags}
    (w/'library.xml').write_bytes(plistlib.dumps({'Library Persistent ID':'00000000000000AA','Tracks':rows,'Playlists':[]}))
    def digest(name): return hashlib.sha256((w/name).read_bytes()).hexdigest()
    originals={n:digest(n) for n in ('fixture.mp4','fixture.m4b','fixture.pdf','library.xml')}
    box=['bwrap','--unshare-net','--unshare-pid','--die-with-parent','--new-session','--clearenv','--ro-bind','/usr','/usr','--ro-bind','/etc','/etc','--dev','/dev','--proc','/proc','--tmpfs','/tmp']
    for name in ('bin','sbin','lib','lib64'):
        q=pathlib.Path('/')/name
        if q.is_symlink():box+=['--symlink',os.readlink(q),str(q)]
        elif q.is_dir():box+=['--ro-bind',str(q),str(q)]
    box+=['--ro-bind',str(cli),'/rockdock','--ro-bind',str(qt),'/rockdock-qt','--bind',str(w),'/work','--chdir','/work']
    for k,v in {'HOME':'/work','PATH':'/usr/bin:/bin','XDG_CONFIG_HOME':'/work/config','XDG_CACHE_HOME':'/work/cache','XDG_DATA_HOME':'/work/data','XDG_RUNTIME_DIR':'/work/runtime','QT_QPA_PLATFORM':'offscreen','QT_QUICK_BACKEND':'software','QT_QUICK_CONTROLS_STYLE':'Fusion','QT_MEDIA_BACKEND':'ffmpeg'}.items():box+=['--setenv',k,v]
    subprocess.run(box+['/bin/sh','-c','test ! -e /home && test ! -e /dev/bus/usb && test ! -e /dev/snd && test ! -e /run/user'],check=True)
    subprocess.run(box+['/rockdock','cache-build','/work/library.xml','/work/catalog.sqlite'],check=True,timeout=30)
    run=box+['--setenv','ROCKDOCK_QT_CAPTURE','/work/qt.png','--setenv','ROCKDOCK_QT_CAPTURE_MODE','media-categories']
    if a.virtual_wayland:
        run+=['--setenv','QT_QPA_PLATFORM','wayland','--unsetenv','QT_QUICK_BACKEND','--setenv','QSG_RHI_BACKEND','opengl','--setenv','LIBGL_ALWAYS_SOFTWARE','1','--setenv','EGL_PLATFORM','wayland','--setenv','__EGL_VENDOR_LIBRARY_FILENAMES','/usr/share/glvnd/egl_vendor.d/50_mesa.json']
        run+=['dbus-run-session','--','/bin/bash','-c', '''set -eu
kwin_wayland --virtual --width 1360 --height 790 --socket wayland-media-smoke --no-lockscreen >/work/kwin.log 2>&1 & kp=$!
trap 'kill "$kp" 2>/dev/null || true' EXIT
for i in $(seq 1 50); do test -S "$XDG_RUNTIME_DIR/wayland-media-smoke" && break; sleep .2; done
test -S "$XDG_RUNTIME_DIR/wayland-media-smoke"
export WAYLAND_DISPLAY=wayland-media-smoke
/rockdock-qt /work/catalog.sqlite
''']
    else:run+=['/rockdock-qt','/work/catalog.sqlite']
    result=subprocess.run(run,capture_output=True,text=True,timeout=45)
    print(result.stdout);print(result.stderr)
    # Qt can suppress console.log; backend smokeLog writes the verified
    # phase markers directly. A clean exit AND all phases are required.
    markers=('Movie category and native video output active; physical audio muted',
             'Audiobook category and silent native playback active',
             'Book category and guarded local PDF reference active; reader not launched')
    assert result.returncode==0 and all(m in result.stdout+result.stderr for m in markers), f'Native GUI smoke failed (exit {result.returncode})'
    assert (w/'qt.png').is_file(),'No video screenshot'
    assert all(digest(n)==h for n,h in originals.items()),'Original synthetic inputs changed'
    if a.capture:
        with a.capture.open('xb') as f:f.write((w/'qt.png').read_bytes())
    if a.virtual_wayland:
        from PIL import Image
        picture=Image.open(w/'qt.png').convert('RGB')
        # Synthetic blue frame must occupy a substantial area, not just a
        # theme highlight. A decoded frame's dimensions alone are insufficient.
        width,height=picture.size
        center=picture.crop((width//8,height//5,width*7//8,height*4//5))
        pixels=center.get_flattened_data() if hasattr(center,"get_flattened_data") else center.getdata()
        blue=sum(1 for r,g,b in pixels if b>150 and b>r+100 and b>g+100)
        assert blue>width*height//20, f'No actual blue movie image rendered ({blue} blue pixels)'
        print(f'Native virtual-Wayland compositor rendered {blue} blue video pixels')
    else: print('Offscreen software path verifies playback dispatch, not rendered video pixels.')
    print('Native GUI categories, video and audiobook playback, and guarded book reference passed; no USB, network or physical sound.')
