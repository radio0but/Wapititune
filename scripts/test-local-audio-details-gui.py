#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual Qt explicit technical File-tab inspection: synthetic WAV, no playback.
Native ITL and source bytes unchanged; second isolated XML case refuses protected
and remote references. No actual user media, network, devices or physical audio.
"""
import argparse,hashlib,os,pathlib,plistlib,subprocess,tempfile,wave
p=argparse.ArgumentParser();p.add_argument('cli',type=pathlib.Path);p.add_argument('qt',type=pathlib.Path);p.add_argument('--capture',type=pathlib.Path);a=p.parse_args()
cli=a.cli.resolve(strict=True);qt=a.qt.resolve(strict=True)
for refused in (False,True):
    with tempfile.TemporaryDirectory(prefix='wapititune-local-audio-details-gui-') as td:
        w=pathlib.Path(td)
        for n in ('runtime','cache','media','library'):(w/n).mkdir(mode=0o700)
        with wave.open(str(w/'media/fixture.wav'),'wb') as f:
            f.setnchannels(2);f.setsampwidth(2);f.setframerate(22050);f.writeframes(b'\0'*22050*2*2*2)
        digest=lambda n:hashlib.sha256((w/n).read_bytes()).hexdigest()
        originals={'media/fixture.wav':digest('media/fixture.wav')}
        box=['bwrap','--unshare-all','--die-with-parent','--new-session','--clearenv','--ro-bind','/usr','/usr','--ro-bind','/etc','/etc','--dev','/dev','--proc','/proc','--tmpfs','/tmp']
        for n in ('bin','sbin','lib','lib64'):
            q=pathlib.Path('/')/n
            if q.is_symlink():box+=['--symlink',os.readlink(q),str(q)]
            elif q.is_dir():box+=['--ro-bind',str(q),str(q)]
        box+=['--ro-bind',str(cli),'/rockdock','--ro-bind',str(qt),'/rockdock-qt','--bind',str(w),'/work','--ro-bind',str(w/'media'),'/work/media','--chdir','/work']
        for k,v in {'HOME':'/work','PATH':'/usr/bin:/bin','XDG_CONFIG_HOME':'/work/config','XDG_CACHE_HOME':'/work/cache','XDG_DATA_HOME':'/work/data','XDG_RUNTIME_DIR':'/work/runtime','QT_QPA_PLATFORM':'offscreen','QT_QUICK_BACKEND':'software','QT_QUICK_CONTROLS_STYLE':'Fusion','QT_MEDIA_BACKEND':'ffmpeg'}.items():box+=['--setenv',k,v]
        subprocess.run(box+['/bin/sh','-c','test ! -e /home && test ! -e /dev/snd && test ! -e /dev/bus/usb && test ! -e /run/user'],check=True)
        if refused:
            payload={'Library Persistent ID':'00000000000000AA','Tracks':{'1':{'Track ID':1,'Persistent ID':'0000000000000001','Name':'Protected synthetic reference','Protected':True,'Location':'file:///work/media/fixture.wav'},'2':{'Track ID':2,'Persistent ID':'0000000000000002','Name':'Remote synthetic reference','Location':'https://example.invalid/fixture.wav'}},'Playlists':[]}
            (w/'library.xml').write_bytes(plistlib.dumps(payload));originals['library.xml']=digest('library.xml')
            source='catalog.sqlite'
            subprocess.run(box+['/rockdock','cache-build','/work/library.xml','/work/'+source],check=True,timeout=20)
        else:
            source='library/Test.itl'
            subprocess.run(box+['/rockdock','create-itl-experimental','/work/media','/work/'+source],check=True,timeout=20)
            originals[source]=digest(source)
        mode='local-audio-details-refuse' if refused else 'local-audio-details'
        marker='Technical File inspection refuses protected and remote references' if refused else 'Technical File inspection explicit click; PCM 22050 Hz 2 channels 16 bits; stored native fields unchanged'
        result=subprocess.run(box+['--setenv','ROCKDOCK_QT_CAPTURE','/work/capture.png','--setenv','ROCKDOCK_QT_CAPTURE_MODE',mode,'/rockdock-qt','/work/'+source],capture_output=True,text=True,timeout=45)
        print(result.stdout,result.stderr)
        assert result.returncode==0 and marker in result.stdout+result.stderr,result.returncode
        assert (w/'capture.png').stat().st_size>5000
        assert all(digest(n)==h for n,h in originals.items())
        assert not list((w/'library').glob('.wapititune-edit-backup-*.itl'))
        if a.capture and not refused:
            with a.capture.open('xb') as f:f.write((w/'capture.png').read_bytes())
print('Actual Qt explicit File-tab inspection and guarded refusals passed; original media and native ITL unchanged.')
