#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual Qt mixed native source review and refusal. Synthetic files only.
Input media and native revision/ownership bytes must be unchanged.
"""
import argparse,hashlib,json,os,pathlib,subprocess,tempfile,wave
p=argparse.ArgumentParser();p.add_argument('cli',type=pathlib.Path);p.add_argument('qt',type=pathlib.Path);p.add_argument('--capture',type=pathlib.Path);p.add_argument('--language',choices=['fr_CA.UTF-8','en_US.UTF-8'],default='fr_CA.UTF-8');a=p.parse_args()
cli=a.cli.resolve(strict=True);qt=a.qt.resolve(strict=True)
with tempfile.TemporaryDirectory(prefix='wapititune-native-mixed-review-gui-') as td:
    w=pathlib.Path(td)
    for n in ('runtime','cache','music','mixed','library','config/rockdock'):(w/n).mkdir(mode=0o700,parents=True)
    for name in ('music/initial.wav','mixed/fixture.wav'):
        with wave.open(str(w/name),'wb') as f:
            f.setnchannels(1);f.setsampwidth(2);f.setframerate(22050);f.writeframes(b'\0'*22050*2)
    subprocess.run(['/usr/bin/ffmpeg','-nostdin','-loglevel','error','-threads','1','-f','lavfi','-i','color=c=blue:s=160x96:r=10','-t','0.5','-an','-c:v','libx264','-threads','1','-f','mp4',str(w/'mixed/fixture.m4v')],check=True)
    (w/'mixed/fixture.pdf').write_bytes(b'%PDF-1.4\n% Synthetic signature only')
    (w/'mixed/cover.jpg').write_bytes(b'Synthetic ignored sidecar')
    (w/'config/rockdock/settings.json').write_text(json.dumps({'version':1,'copy_files':False,'media_parent':'/work','media_name':'Not to be created'}))
    digest=lambda n:hashlib.sha256(n.read_bytes()).hexdigest()
    originals={n:digest(n) for d in (w/'music',w/'mixed') for n in d.iterdir()}
    box=['bwrap','--unshare-all','--die-with-parent','--new-session','--clearenv','--ro-bind','/usr','/usr','--ro-bind','/etc','/etc','--dev','/dev','--proc','/proc','--tmpfs','/tmp']
    for n in ('bin','sbin','lib','lib64'):
        q=pathlib.Path('/')/n
        if q.is_symlink():box+=['--symlink',os.readlink(q),str(q)]
        elif q.is_dir():box+=['--ro-bind',str(q),str(q)]
    box+=['--ro-bind',str(cli),'/rockdock','--ro-bind',str(qt),'/rockdock-qt','--bind',str(w),'/work','--ro-bind',str(w/'music'),'/work/music','--ro-bind',str(w/'mixed'),'/work/mixed','--chdir','/work']
    for k,v in {'HOME':'/work','LANG':a.language,'PATH':'/usr/bin:/bin','XDG_CONFIG_HOME':'/work/config','XDG_CACHE_HOME':'/work/cache','XDG_DATA_HOME':'/work/data','XDG_RUNTIME_DIR':'/work/runtime','QT_QPA_PLATFORM':'offscreen','QT_QUICK_BACKEND':'software','QT_QUICK_CONTROLS_STYLE':'Fusion','QT_MEDIA_BACKEND':'ffmpeg'}.items():box+=['--setenv',k,v]
    subprocess.run(box+['/bin/sh','-c','test ! -e /home && test ! -e /dev/snd && test ! -e /dev/bus/usb && test ! -e /run/user'],check=True)
    dest='library/Test.itl'
    subprocess.run(box+['/rockdock','create-itl-experimental','/work/music','/work/'+dest],check=True,timeout=20)
    initial={n:digest(n) for n in (w/'library').iterdir() if n.is_file()}
    # Standalone compatibility CLI is also read-only, reports exact groups.
    result=subprocess.run(box+['/rockdock','preview-native-media','/work/mixed'],capture_output=True,text=True,check=True,timeout=30)
    report=json.loads(result.stdout);assert report['read_only'] and report['native_format_blocked']
    assert report['eligible_profile_count']==1 and report['recognized_unscanned_media']['count']==2 and report['other_unscanned_files']==1
    assert {(pathlib.Path(r['path']).name)for r in report['recognized_unscanned_media']['examples']}=={'fixture.m4v','fixture.pdf'}
    result=subprocess.run(box+['--setenv','ROCKDOCK_QT_CAPTURE','/work/capture.png','--setenv','ROCKDOCK_QT_CAPTURE_MODE','native-mixed-review','--setenv','ROCKDOCK_QT_TEST_APPEND','/work/mixed','/rockdock-qt','/work/'+dest],capture_output=True,text=True,timeout=50)
    print(result.stdout,result.stderr)
    assert result.returncode==0 and 'Native mixed selection preview and full append refusal; no subset published' in result.stdout+result.stderr,result.returncode
    assert 'Localized refusal summary, exact two paths, selectable raw details, plain text verified' in result.stdout+result.stderr
    assert (w/'capture.png').stat().st_size>5000
    assert all(digest(n)==h for n,h in originals.items())
    assert {n:digest(n) for n in (w/'library').iterdir() if n.is_file()}==initial
    assert not (w/'Not to be created').exists()
    if a.capture:
        with a.capture.open('xb') as f:f.write((w/'capture.png').read_bytes())
print('Actual native mixed source CLI/QML preview and refusal preserved all original media, ITL and owner marker bytes.')
