#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual Qt synthetic historical-ITL migration, stat-only; run isolated."""
import json, os, pathlib, sqlite3, subprocess, sys, tempfile, threading
from urllib.parse import unquote, urlsplit
from smoke import ROOT, BIN
sys.path.insert(0,str(ROOT/'tests'))
from synthetic_itl import make_fixture

def main():
    with tempfile.TemporaryDirectory(prefix='wapititune-historical-migration-qt-') as td:
        d=pathlib.Path(td); src=d/'iTunes Library.itl'
        raw=make_fixture([(1,'Fictional A','Artist','Album','C:/Music/song.wav'),
                          (2,'Fictional B','Artist','Album','D:/Music/song.wav'),
                          (3,'Fictional C','Artist','Album','//server/share/other.wav')],[1,2,1])
        src.write_bytes(raw)
        c=d/'Linux C'; disk=d/'Linux D'; unc=d/'Linux UNC'
        for path in (c,disk,unc):path.mkdir()
        # No playable audio; no contents will be read by association.
        a=c/'song.wav';b=disk/'song.wav';a.write_bytes(b'fictional');b.write_bytes(b'fictional')
        good=[{'source':'C:/Music','destination':str(c)},{'source':'D:/Music','destination':str(disk)}]
        cases=[('missing',good+[{'source':'//server/share','destination':str(unc)}]),
               ('collision',[good[0],{'source':'D:/Music','destination':str(c)}]),
               ('ambiguous',good+[{'source':'c:/MUSIC','destination':str(disk)}]),
               ('stale',good),('success',good)]
        for mode,rules in cases:
            cfg=d/('config-'+mode);cache=d/('cache-'+mode);cfg.mkdir();cache.mkdir()
            cap=d/(mode+'.png')
            env=os.environ|{'QT_QPA_PLATFORM':'offscreen','QT_QUICK_BACKEND':'software','QT_QUICK_CONTROLS_STYLE':'Fusion',
                'XDG_CONFIG_HOME':str(cfg),'XDG_CACHE_HOME':str(cache),'ROCKDOCK_QT_CAPTURE_MODE':'historical-migration-'+mode,
                'ROCKDOCK_QT_CAPTURE':str(cap),'ROCKDOCK_QT_TEST_LOCATION_RULES':json.dumps(rules)}
            proc=subprocess.Popen([str(BIN),str(src)],env=env,stdout=subprocess.PIPE,stderr=subprocess.STDOUT,text=True,bufsize=1)
            logs=[];staled=[]
            def drain():
                for line in proc.stdout:
                    logs.append(line)
                    if mode=='stale' and 'HISTORICAL-MIGRATION-STALE-READY' in line:
                        a.unlink();staled.append(True)
            t=threading.Thread(target=drain,daemon=True);t.start()
            try:rc=proc.wait(timeout=35)
            except subprocess.TimeoutExpired:
                proc.kill();proc.wait();raise
            finally:t.join(timeout=3);print(mode,''.join(logs))
            assert rc==0,(mode,rc,logs)
            assert cap.stat().st_size>5000
            assert src.read_bytes()==raw
            if mode=='stale':
                assert staled==[True] and not a.exists();a.write_bytes(b'fictional')
            indexes=list(cache.rglob('*.sqlite'))
            assert len(indexes)==(2 if mode=='success' else 1), (mode,indexes)
            for index in indexes:assert index.stat().st_mode&0o777==0o400
            if mode=='success':
                for index in indexes:
                    with sqlite3.connect(index.as_uri()+'?mode=ro',uri=True) as conn:
                        rows={str(i):json.loads(v) for i,v in conn.execute('SELECT track_id,raw FROM tracks')}
                        members=[str(i) for (i,) in conn.execute('SELECT track_id FROM playlist_items ORDER BY position')]
                    assert members==['1','2','1']; assert rows['3']['RockDock Original Location']=='//server/share/other.wav'
                    assert [rows[str(i)]['Persistent ID'] for i in (1,2,3)]==[f'{0xA000000000000000+i:016X}' for i in (1,2,3)]
                    if rows['1']['Location'].startswith('file:///'):
                        assert pathlib.Path(unquote(urlsplit(rows['1']['Location']).path))==a
                        assert pathlib.Path(unquote(urlsplit(rows['2']['Location']).path))==b
                        assert rows['1']['RockDock Original Location']=='C:/Music/song.wav'
                assert any('verified mapped index PASS' in line for line in logs)
            assert a.read_bytes()==b.read_bytes()==b'fictional'
        print('Actual Qt historical ITL migration: mixed groups, missing/collision/ambiguity and stale refusal; approved C/D mapping preserves UNC, A-B-A and source bytes.')
if __name__=='__main__':main()
