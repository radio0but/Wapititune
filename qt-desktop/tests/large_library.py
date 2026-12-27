#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Real Qt offscreen navigation on 40k fake metadata only, no media reads."""
import os, sys, plistlib, sqlite3, tempfile, subprocess, pathlib, shutil, time, hashlib
ROOT=pathlib.Path(__file__).resolve().parents[2]
CLI=ROOT/"target/debug/rockdock";QT=ROOT/"qt-desktop/target/debug/rockdock-qt"
out=pathlib.Path(sys.argv[1]).resolve()
out.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory(prefix="rockdock-qt-40k-") as td:
    td=pathlib.Path(td)
    xml=td/"library.xml";db=td/"catalog.sqlite"
    tracks={str(i):{"Track ID":i,"Persistent ID":f"{i:016X}","Name":f"Fictional title {i:05}","Artist":("Artist huge" if i<=1000 else f"Artist {i%500:03}"),"Album":f"Album {i%5000:04}","Genre":f"Genre {i%400:03}","Composer":f"Composer {i%600:03}","Year":1980+i%40,"Track Number":1+i%12,"Total Time":180000+i%5000} for i in range(1,40001)}
    xml.write_bytes(plistlib.dumps({"Library Persistent ID":"1234567890123456","Tracks":tracks,"Playlists":[{"Name":"Continuous repeat","Playlist Persistent ID":"0000000000000123","Playlist Items":[{"Track ID":1+(i%2)} for i in range(104)]}]}));del tracks
    digest=hashlib.sha256(xml.read_bytes()).hexdigest()
    start=time.perf_counter();p=subprocess.run([str(CLI),"cache-build",str(xml),str(db)],capture_output=True,text=True,check=True);print("Synthetic XML → SQLite",round((time.perf_counter()-start)*1000,2),"ms")
    old=td/"legacy.sqlite";shutil.copyfile(db,old)
    with sqlite3.connect(old) as c:
        c.execute("DROP INDEX tracks_reference_order");c.execute("DROP INDEX tracks_title_order");c.execute("ALTER TABLE tracks DROP COLUMN search_text")
    def fingerprint(path):
        h=hashlib.sha256()
        with sqlite3.connect(f"file:{path}?mode=ro",uri=True) as c:
            for row in c.execute("SELECT track_id,raw FROM tracks ORDER BY track_id"):h.update(repr(row).encode())
        return h.hexdigest()
    before=fingerprint(old)
    for mode,path in (("large-library",db),("large-library-page400",db),("large-library-optimize",old)):
        capture=out/(mode+".png");assert not capture.exists()
        env=os.environ|{"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion","XDG_CONFIG_HOME":str(td/("config-"+mode)),"ROCKDOCK_QT_CAPTURE_MODE":mode,"ROCKDOCK_QT_CAPTURE":str(capture)}
        p=subprocess.run([str(QT),str(path)],env=env,capture_output=True,text=True,timeout=35)
        print(mode,p.stdout,p.stderr);assert p.returncode==0,p.returncode;assert capture.stat().st_size>5000
    assert fingerprint(old)==before==fingerprint(db)
    with sqlite3.connect(f"file:{old}?mode=ro",uri=True) as c:
        assert c.execute("SELECT count(*) FROM tracks").fetchone()[0]==40000
        assert c.execute("SELECT count(*) FROM tracks WHERE search_text<>''").fetchone()[0]==40000
    assert hashlib.sha256(xml.read_bytes()).hexdigest()==digest
    print("40k native Qt continuous navigation, bounded windows, cross-window repeated playlist, search and metadata-only upgrade verified; source XML/raw records unchanged.")
