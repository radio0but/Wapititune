#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Synthetic-only native audiobook append GUI regression (no physical sound).
Pass compiled CLI and Qt executables; no source library or device is accessed.
"""
import argparse, hashlib, json, os, pathlib, subprocess, tempfile, sqlite3
p=argparse.ArgumentParser()
p.add_argument('cli',type=pathlib.Path)
p.add_argument('qt',type=pathlib.Path)
p.add_argument('--capture',type=pathlib.Path)
a=p.parse_args()
cli=a.cli.resolve(strict=True);qt=a.qt.resolve(strict=True)
with tempfile.TemporaryDirectory(prefix='wapititune-aac-book-gui-') as td:
    w=pathlib.Path(td)
    for name in ('runtime','cache','music','books','library','config/rockdock'):
        (w/name).mkdir(mode=0o700,parents=True)
    def ffmpeg(*args):
        subprocess.run(['/usr/bin/ffmpeg','-nostdin','-loglevel','error','-threads','1',*args],check=True)
    ffmpeg('-f','lavfi','-i','anullsrc=r=44100:cl=stereo','-t','1','-c:a','libmp3lame','-metadata','title=Synthetic music','-metadata','artist=Music test artist','-metadata','album=Music test album',str(w/'music/a.mp3'))
    ffmpeg('-f','lavfi','-i','anullsrc=r=22050:cl=mono','-t','2','-c:a','aac','-movie_timescale','22050','-use_editlist','1','-metadata','media_type=2','-metadata','title=Synthetic audiobook','-metadata','artist=Book test author','-metadata','album=Book test volume',str(w/'books/b.m4b'))
    (w/'config/rockdock/settings.json').write_text(json.dumps({'version':1,'copy_files':False,'media_parent':'/work','media_name':'Not to be created'}))
    def digest(n):return hashlib.sha256((w/n).read_bytes()).hexdigest()
    before={n:digest(n) for n in ('music/a.mp3','books/b.m4b')}
    box=['bwrap','--unshare-all','--die-with-parent','--new-session','--clearenv','--ro-bind','/usr','/usr','--ro-bind','/etc','/etc','--dev','/dev','--proc','/proc','--tmpfs','/tmp']
    for n in ('bin','sbin','lib','lib64'):
        q=pathlib.Path('/')/n
        if q.is_symlink():box+=['--symlink',os.readlink(q),str(q)]
        elif q.is_dir():box+=['--ro-bind',str(q),str(q)]
    box+=['--ro-bind',str(cli),'/rockdock','--ro-bind',str(qt),'/rockdock-qt','--bind',str(w),'/work','--ro-bind',str(w/'music'),'/work/music','--ro-bind',str(w/'books'),'/work/books','--chdir','/work']
    for k,v in {'HOME':'/work','PATH':'/usr/bin:/bin','XDG_CONFIG_HOME':'/work/config','XDG_CACHE_HOME':'/work/cache','XDG_DATA_HOME':'/work/data','XDG_RUNTIME_DIR':'/work/runtime','QT_QPA_PLATFORM':'offscreen','QT_QUICK_BACKEND':'software','QT_QUICK_CONTROLS_STYLE':'Fusion','QT_MEDIA_BACKEND':'ffmpeg'}.items():
        box+=['--setenv',k,v]
    subprocess.run(box+['/bin/sh','-c','test ! -e /home && test ! -e /dev/snd && test ! -e /dev/bus/usb && test ! -e /run/user'],check=True)
    dest='library/Test.itl'
    subprocess.run(box+['/rockdock','create-itl-experimental','/work/music','/work/'+dest],check=True,timeout=30)
    original=digest(dest)
    # The profile is validated by real scanner/GUI, and not injected as a metadata-only TrackSpec.
    run=box+['--setenv','ROCKDOCK_QT_CAPTURE','/work/capture.png','--setenv','ROCKDOCK_QT_CAPTURE_MODE','native-aac-book','--setenv','ROCKDOCK_QT_TEST_APPEND','/work/books','/rockdock-qt','/work/'+dest]
    result=subprocess.run(run,capture_output=True,text=True,timeout=55)
    print(result.stdout,result.stderr)
    assert result.returncode==0 and 'Native AAC import: combined tracks contains music and book; Audiobooks view contains only book, title preserved' in result.stdout+result.stderr
    assert (w/'capture.png').stat().st_size>5000
    backups=list((w/'library').glob('.wapititune-edit-backup-*.itl'))
    assert len(backups)==1 and hashlib.sha256(backups[0].read_bytes()).hexdigest()==original
    assert digest(dest)!=original and not (w/'Not to be created').exists()
    changed=digest(dest)
    # Independent actual native ITL projection, not UI count alone. The
    # current combined Morceaux view is distinct from native Music membership.
    subprocess.run(box+['/rockdock','import-itl-experimental','/work/'+dest,'/work/projection.sqlite'],check=True,timeout=30)
    with sqlite3.connect('file:'+str(w/'projection.sqlite')+'?mode=ro',uri=True) as db:
        tracks={int(i):json.loads(raw) for i,raw in db.execute("SELECT track_id,raw FROM tracks")}
        lists=[json.loads(raw) for _,raw in db.execute("SELECT ordinal,raw FROM playlists ORDER BY ordinal")]
    music=next(i for i,row in tracks.items() if row['Name']=='Synthetic music')
    book=next(i for i,row in tracks.items() if row['Name']=='Synthetic audiobook')
    def members(n):return [item['Track ID'] for item in lists[n]['Playlist Items']]
    assert len(tracks)==2 and len(lists)==14 and members(0)==[music,book]
    assert members(1)==[music] and members(2)==[music] and members(12)==[book]
    assert changed==digest(dest),'Native ITL changed during independent read-only projection'
    assert all(digest(n)==h for n,h in before.items())
    if a.capture:
        with a.capture.open('xb') as f:f.write((w/'capture.png').read_bytes())
    print('Native AAC synthetic GUI append, combined tracks, Audiobooks-only view and distinct native system memberships passed; original media and pre-edit ITL backup hashes intact.')
