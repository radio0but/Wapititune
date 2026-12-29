#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Synthetic native GUI regression for the explicit original-cover workflow.
No user media, actual desktop/audio, USB or network. Run after integration.
--current tests embedding a previously configured catalogue cover without selecting a second file.
"""
import argparse, hashlib, os, pathlib, plistlib, subprocess, tempfile, sqlite3
p=argparse.ArgumentParser();p.add_argument('cli',type=pathlib.Path);p.add_argument('qt',type=pathlib.Path);p.add_argument('--capture',type=pathlib.Path);p.add_argument('--current',action='store_true');a=p.parse_args()
cli=a.cli.resolve(strict=True);qt=a.qt.resolve(strict=True)
with tempfile.TemporaryDirectory(prefix='wapititune-file-artwork-') as td:
    w=pathlib.Path(td);(w/'runtime').mkdir(mode=0o700)
    source=w/'fixture.mp3';cover=w/'cover.png'
    subprocess.run(['/usr/bin/ffmpeg','-nostdin','-v','error','-threads','1','-f','lavfi','-i','anullsrc=channel_layout=stereo:sample_rate=44100','-t','0.4','-c:a','libmp3lame','-metadata','title=Synthetic artwork test',str(source)],check=True)
    cover.write_bytes(bytes.fromhex('89504e470d0a1a0a0000000d49484452000000010000000108060000001f15c4890000000d49444154789c6360606060000000050001a5f645400000000049454e44ae426082'))
    def pcm():return subprocess.run(['/usr/bin/ffmpeg','-nostdin','-v','error','-threads','1','-protocol_whitelist','file,pipe','-i',str(source),'-map','0:a:0','-vn','-f','s16le','-c:a','pcm_s16le','pipe:1'],check=True,capture_output=True).stdout
    original=source.read_bytes();decoded=pcm();assert decoded
    row={'Track ID':1,'Persistent ID':'0000000000000001','Name':'Synthetic artwork test','Location':'file:///work/fixture.mp3','Kind':'MPEG audio file'}
    (w/'library.xml').write_bytes(plistlib.dumps({'Library Persistent ID':'00000000000000AA','Tracks':{'1':row},'Playlists':[]}))
    box=['bwrap','--unshare-net','--unshare-pid','--die-with-parent','--new-session','--clearenv','--ro-bind','/usr','/usr','--ro-bind','/etc','/etc','--dev','/dev','--proc','/proc','--tmpfs','/tmp']
    for n in ('bin','sbin','lib','lib64'):
        q=pathlib.Path('/')/n
        if q.is_symlink():box+=['--symlink',os.readlink(q),str(q)]
        elif q.is_dir():box+=['--ro-bind',str(q),str(q)]
    box+=['--ro-bind',str(cli),'/rockdock','--ro-bind',str(qt),'/rockdock-qt','--bind',str(w),'/work','--chdir','/work']
    for k,v in {'HOME':'/work','PATH':'/usr/bin:/bin','XDG_CONFIG_HOME':'/work/config','XDG_CACHE_HOME':'/work/cache','XDG_DATA_HOME':'/work/data','XDG_RUNTIME_DIR':'/work/runtime','QT_QPA_PLATFORM':'offscreen','QT_QUICK_BACKEND':'software','QT_QUICK_CONTROLS_STYLE':'Fusion','QT_MEDIA_BACKEND':'ffmpeg'}.items():box+=['--setenv',k,v]
    subprocess.run(box+['/bin/sh','-c','test ! -e /home && test ! -e /dev/snd && test ! -e /dev/bus/usb && test ! -e /run/user'],check=True)
    subprocess.run(box+['/rockdock','cache-build','/work/library.xml','/work/catalog.sqlite'],check=True,timeout=30)
    if a.current:
        sha=hashlib.sha256(cover.read_bytes()).hexdigest()
        with sqlite3.connect(w/'catalog.sqlite') as cx:
            cx.execute('CREATE TABLE IF NOT EXISTS artwork_blobs(sha TEXT PRIMARY KEY,encoded TEXT NOT NULL)');cx.execute('CREATE TABLE IF NOT EXISTS artwork_links(track_id TEXT PRIMARY KEY,sha TEXT NOT NULL)');cx.execute('INSERT INTO artwork_blobs VALUES(?,?)',(sha,cover.read_bytes().hex()));cx.execute('INSERT INTO artwork_links VALUES(?,?)',('1',sha))
    cat_sha=hashlib.sha256((w/'catalog.sqlite').read_bytes()).hexdigest()
    result=subprocess.run(box+['--setenv','ROCKDOCK_QT_CAPTURE','/work/cover-review.png','--setenv','ROCKDOCK_QT_CAPTURE_MODE','file-artwork-current' if a.current else 'file-artwork-original','--setenv','ROCKDOCK_QT_TEST_COVER','/work/cover.png','/rockdock-qt','/work/catalog.sqlite'],capture_output=True,text=True,timeout=40)
    print(result.stdout);print(result.stderr)
    assert result.returncode==0 and 'WAPITITUNE_FILE_ARTWORK_ORIGINAL_OK' in result.stderr and 'Explicit original artwork review visible; replacement disabled until checkbox' in result.stderr
    backups=list(w.glob('fixture.mp3.wapititune-backup-*'));assert len(backups)==1 and backups[0].read_bytes()==original
    assert source.read_bytes()!=original and pcm()==decoded
    embedded=subprocess.run(['/usr/bin/ffmpeg','-nostdin','-v','error','-protocol_whitelist','file,pipe','-i',str(source),'-map','0:v:0','-c:v','copy','-f','image2pipe','pipe:1'],check=True,capture_output=True).stdout
    assert embedded==cover.read_bytes(), 'Independent reader did not extract the exact configured cover'
    assert hashlib.sha256((w/'catalog.sqlite').read_bytes()).hexdigest()==cat_sha
    assert (w/'cover-review.png').is_file()
    if a.capture:
        with a.capture.open('xb') as f:f.write((w/'cover-review.png').read_bytes())
    print('Explicit selected-file review and confirmation, exact backup, decoded PCM and catalogue verified; no physical audio/device/desktop.')
