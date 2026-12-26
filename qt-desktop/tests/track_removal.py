#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Native Qt actual key and mouse tests using non-audio presence fixtures."""
import os, plistlib, sqlite3, subprocess, sys, tempfile
from pathlib import Path
from smoke import ROOT, BIN

def main():
    dest=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else None
    with tempfile.TemporaryDirectory(prefix='rockdock-remove-qt-') as t:
        d=Path(t);xml=d/'source.xml';db=d/'catalog.sqlite';media=d/'immutable.mp3';media.write_bytes(b'fictional presence only')
        tracks={str(i):{'Track ID':i,'Persistent ID':f'{i:016X}','Name':f'Titre fictif {i}','Artist':'Fictif','Album':'Disque fictif','Location':media.as_uri(),'Total Time':1000*i} for i in range(1,4)}
        original={'Library Persistent ID':'1234567890ABCDEF','Tracks':tracks,'Playlists':[{'Name':'Importée A/B/A','Playlist Persistent ID':'ABCDEF0100000000','Playlist Items':[{'Track ID':1},{'Track ID':2},{'Track ID':1},{'Track ID':3}]}]}
        xml.write_bytes(plistlib.dumps(original));source=xml.read_bytes();sentinel=media.read_bytes()
        cli=ROOT/'target/debug/rockdock';subprocess.run([str(cli),'cache-build',str(xml),str(db)],check=True,stdout=subprocess.DEVNULL)
        baseline=db.read_bytes()
        def run(mode):
            cap=(dest or d)/(mode+'.png');assert not cap.exists()
            env=os.environ|{'QT_QPA_PLATFORM':'offscreen','QT_QUICK_BACKEND':'software','QT_QUICK_CONTROLS_STYLE':'Fusion','XDG_CONFIG_HOME':str(d/'config'),'ROCKDOCK_QT_CAPTURE_MODE':mode,'ROCKDOCK_QT_CAPTURE':str(cap)}
            r=subprocess.run([str(BIN),str(db)],env=env,capture_output=True,text=True,timeout=25);print(mode,r.stdout,r.stderr)
            assert r.returncode==0,(mode,r.returncode);assert cap.stat().st_size>5000
        for mode in ('track-removal-preview','track-removal-small','track-removal-cancel'):
            run(mode);assert db.read_bytes()==baseline
        run('track-removal-undo')
        with sqlite3.connect(f'file:{db}?mode=ro',uri=True) as con:
            assert con.execute('SELECT COUNT(*) FROM removed_tracks').fetchone()==(0,)
            assert con.execute('SELECT COUNT(*) FROM tracks').fetchone()==(3,)
            assert [x for(x,) in con.execute('SELECT track_id FROM playlist_items ORDER BY position')]==['1','2','1','3']
        run('track-removal-apply')
        with sqlite3.connect(f'file:{db}?mode=ro',uri=True) as con:
            assert con.execute('SELECT track_id FROM removed_tracks').fetchall()==[('1',)]
            assert con.execute('SELECT COUNT(*) FROM tracks').fetchone()==(3,)
            assert [x for(x,) in con.execute('SELECT track_id FROM playlist_items ORDER BY position')]==['1','2','1','3']
        assert xml.read_bytes()==source and media.read_bytes()==sentinel
        print('Native Qt keyboard Delete review; explicit confirm/cancel, small window, mouse apply/undo, queue invalidated only after commit; all raw tracks/list occurrences and original file/XML bytes preserved.')
if __name__=='__main__':main()
