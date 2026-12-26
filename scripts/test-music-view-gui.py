#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual mixed-media category navigation and UI labels on fictional metadata.
No audio/media files needed, no USB/network/physical display.
"""
import argparse,hashlib,os,pathlib,plistlib,subprocess,tempfile
p=argparse.ArgumentParser();p.add_argument('cli',type=pathlib.Path);p.add_argument('qt',type=pathlib.Path);p.add_argument('--capture',type=pathlib.Path);a=p.parse_args()
cli=a.cli.resolve(strict=True);qt=a.qt.resolve(strict=True)
with tempfile.TemporaryDirectory(prefix='wapititune-music-view-gui-') as td:
    w=pathlib.Path(td)
    for n in ('runtime','cache'):(w/n).mkdir(mode=0o700)
    rows={}
    for i,flag,ext in ((1,None,'mp3'),(2,None,'flac'),(3,'Audiobook','m4b'),(4,'Movie','mp4'),(5,'TV Show','m4v'),(6,'Podcast','mp3'),(7,'Book','pdf')):
        row={'Track ID':i,'Persistent ID':f'{i:016X}','Name':f'Fictional track {i}','Artist':'Shared fictional artist','Album':'Shared fictional album','Location':f'file:///nonexistent/{i}.{ext}'}
        if flag:row[flag]=True
        rows[str(i)]=row
    payload={'Library Persistent ID':'00000000000000AA','Tracks':rows,'Playlists':[{'Name':'Mixed fictional list','Playlist Persistent ID':'00000000000000BB','Playlist Items':[{'Track ID':i}for i in (1,3,1)]}]}
    (w/'library.xml').write_bytes(plistlib.dumps(payload))
    original=hashlib.sha256((w/'library.xml').read_bytes()).hexdigest()
    box=['bwrap','--unshare-all','--die-with-parent','--new-session','--clearenv','--ro-bind','/usr','/usr','--ro-bind','/etc','/etc','--dev','/dev','--proc','/proc','--tmpfs','/tmp']
    for n in ('bin','sbin','lib','lib64'):
        q=pathlib.Path('/')/n
        if q.is_symlink():box+=['--symlink',os.readlink(q),str(q)]
        elif q.is_dir():box+=['--ro-bind',str(q),str(q)]
    box+=['--ro-bind',str(cli),'/rockdock','--ro-bind',str(qt),'/rockdock-qt','--bind',str(w),'/work','--chdir','/work']
    for k,v in {'HOME':'/work','PATH':'/usr/bin:/bin','XDG_CONFIG_HOME':'/work/config','XDG_CACHE_HOME':'/work/cache','XDG_DATA_HOME':'/work/data','XDG_RUNTIME_DIR':'/work/runtime','QT_QPA_PLATFORM':'offscreen','QT_QUICK_BACKEND':'software','QT_QUICK_CONTROLS_STYLE':'Fusion','QT_MEDIA_BACKEND':'ffmpeg'}.items():box+=['--setenv',k,v]
    subprocess.run(box+['/bin/sh','-c','test ! -e /home && test ! -e /dev/snd && test ! -e /dev/bus/usb && test ! -e /run/user'],check=True)
    subprocess.run(box+['/rockdock','cache-build','/work/library.xml','/work/catalog.sqlite'],check=True,timeout=20)
    result=subprocess.run(box+['--setenv','ROCKDOCK_QT_CAPTURE','/work/capture.png','--setenv','ROCKDOCK_QT_CAPTURE_MODE','music-view-scope','/rockdock-qt','/work/catalog.sqlite'],capture_output=True,text=True,timeout=30)
    print(result.stdout,result.stderr)
    markers=('Music-only views and category labels, album count, navigation restore, mixed explicit playlist PASS',
             'Actual menu actions and hidden keyboard, Music/All/Audiobooks column scope PASS')
    assert result.returncode==0 and all(m in result.stdout+result.stderr for m in markers),(result.returncode,result.stdout,result.stderr)
    assert (w/'capture.png').stat().st_size>5000
    assert hashlib.sha256((w/'library.xml').read_bytes()).hexdigest()==original
    if a.capture:
        with a.capture.open('xb') as f:f.write((w/'capture.png').read_bytes())
    print('Native Qt music-specific views, all-media labels, category navigation and explicit mixed playlist passed.')
