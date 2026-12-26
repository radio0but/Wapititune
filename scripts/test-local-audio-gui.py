#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual Qt playback transport matrix, synthetic silence only; no USB/network/audio.
Requires compiled CLI/Qt and ffmpeg. Unlike decoder harness, tests the app's
native catalog routing, play/pause/seek/resume and volume control per format.
"""
import argparse,hashlib,os,pathlib,plistlib,subprocess,tempfile
p=argparse.ArgumentParser()
p.add_argument('cli',type=pathlib.Path)
p.add_argument('qt',type=pathlib.Path)
p.add_argument('--capture-dir',type=pathlib.Path)
p.add_argument('--native',action='store_true',help='Create a native owned ITL by scanning each actual fixture, rather than importing XML')
a=p.parse_args()
cli=a.cli.resolve(strict=True);qt=a.qt.resolve(strict=True)
for extension,codec in [('flac','flac'),('ogg','libvorbis'),('m4a','alac'),('wav','pcm_s16le')]:
    with tempfile.TemporaryDirectory(prefix='wapititune-audio-gui-') as td:
        w=pathlib.Path(td)
        for n in ('runtime','cache','media','library'):(w/n).mkdir(mode=0o700)
        media=f'media/fixture.{extension}'
        subprocess.run(['/usr/bin/ffmpeg','-nostdin','-loglevel','error','-threads','1','-f','lavfi','-i','anullsrc=r=44100:cl=stereo','-t','4','-c:a',codec,'-metadata','title=Synthetic track','-metadata','artist=Synthetic artist','-metadata','album=Synthetic album',str(w/media)],check=True)
        (w/'library.xml').write_bytes(plistlib.dumps({'Library Persistent ID':'00000000000000AA','Tracks':{'1':{'Track ID':1,'Persistent ID':'0000000000000001','Name':f'Synthetic silent {codec}','Location':'file:///work/'+media,'Total Time':4000}},'Playlists':[]}))
        digest=lambda n:hashlib.sha256((w/n).read_bytes()).hexdigest()
        originals={n:digest(n) for n in (media,'library.xml')}
        box=['bwrap','--unshare-all','--die-with-parent','--new-session','--clearenv','--ro-bind','/usr','/usr','--ro-bind','/etc','/etc','--dev','/dev','--proc','/proc','--tmpfs','/tmp']
        for n in ('bin','sbin','lib','lib64'):
            q=pathlib.Path('/')/n
            if q.is_symlink():box+=['--symlink',os.readlink(q),str(q)]
            elif q.is_dir():box+=['--ro-bind',str(q),str(q)]
        box+=['--ro-bind',str(cli),'/rockdock','--ro-bind',str(qt),'/rockdock-qt','--bind',str(w),'/work','--ro-bind',str(w/'media'),'/work/media','--chdir','/work']
        for k,v in {'HOME':'/work','PATH':'/usr/bin:/bin','XDG_CONFIG_HOME':'/work/config','XDG_CACHE_HOME':'/work/cache','XDG_DATA_HOME':'/work/data','XDG_RUNTIME_DIR':'/work/runtime','QT_QPA_PLATFORM':'offscreen','QT_QUICK_BACKEND':'software','QT_QUICK_CONTROLS_STYLE':'Fusion','QT_MEDIA_BACKEND':'ffmpeg'}.items():box+=['--setenv',k,v]
        subprocess.run(box+['/bin/sh','-c','test ! -e /home && test ! -e /dev/snd && test ! -e /dev/bus/usb && test ! -e /run/user'],check=True)
        if a.native:
            source='library/Test.itl'
            subprocess.run(box+['/rockdock','create-itl-experimental','/work/media','/work/'+source],check=True,timeout=20)
            originals[source]=digest(source)
        else:
            source='catalog.sqlite'
            subprocess.run(box+['/rockdock','cache-build','/work/library.xml','/work/'+source],check=True,timeout=20)
        result=subprocess.run(box+['--setenv','ROCKDOCK_QT_CAPTURE','/work/capture.png','--setenv','ROCKDOCK_QT_PLAYBACK_TEST','1','/rockdock-qt','/work/'+source],capture_output=True,text=True,timeout=30)
        print(extension,codec,result.stdout,result.stderr)
        assert result.returncode==0 and (w/'capture.png').stat().st_size>5000,(extension,result.returncode)
        assert all(digest(n)==h for n,h in originals.items())
        if a.capture_dir:
            with (a.capture_dir/f'{codec}.png').open('xb') as f:f.write((w/'capture.png').read_bytes())
        print('Actual Qt app transport passed:',extension,codec,flush=True)
print('Four actual app playback transport profiles passed; all source hashes intact.')
