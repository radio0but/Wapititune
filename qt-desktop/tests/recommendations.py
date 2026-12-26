#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Native Qt recommendation preview and local editable playlist, offline.
All media are copies of synthetic silence with fictional metadata.
"""
import json,os,plistlib,shutil,sqlite3,subprocess,sys,tempfile
from pathlib import Path
from smoke import ROOT,BIN

def main():
    dest=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else None
    with tempfile.TemporaryDirectory(prefix="rockdock-recommend-") as td:
        d=Path(td);tracks={}
        for i,title,artist,genre in [(1,"After Midnight","Fictional A","Rock"),
            (2,"Electric Skyline","Fictional A","Rock"),(3,"Golden Highway","Fictional B","Rock"),
            (4,"Night Train","Fictional C","Rock"),(5,"Jazz Interlude","Fictional D","Jazz")]:
            media=d/f"track-{i}.flac"
            shutil.copyfile(ROOT/"tests/fixtures/synthetic-silence.flac",media)
            tracks[str(i)]={"Track ID":i,"Persistent ID":f"{i:016X}","Name":title,"Artist":artist,
                "Album":"Test Collection","Genre":genre,"Year":1990+i,"Location":media.as_uri()}
        xml=d/"fixture.xml"
        xml.write_bytes(plistlib.dumps({"Library Persistent ID":"0123456789ABCDEF","Tracks":tracks,"Playlists":[]}))
        old={p:p.read_bytes() for p in d.glob("*.flac")};old[xml]=xml.read_bytes()
        env=os.environ|{"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","XDG_CONFIG_HOME":str(d/"config"),
            "ROCKDOCK_QT_TEST_SOURCE":str(d),"ROCKDOCK_QT_TEST_XML":str(xml)}
        for mode in ["recommendation-preview","recommendation-create","recommendation-direct"]:
            db=d/(mode+".sqlite")
            capture=(dest/(mode+".png")) if dest else d/(mode+".png")
            assert not capture.exists()
            args=env|{"ROCKDOCK_QT_TEST_DEST":str(db),"ROCKDOCK_QT_CAPTURE":str(capture),"ROCKDOCK_QT_CAPTURE_MODE":mode}
            p=subprocess.run([str(BIN)],env=args,capture_output=True,text=True,timeout=30)
            assert p.returncode==0,(mode,p.returncode,p.stdout,p.stderr)
            assert capture.stat().st_size>5000
            with sqlite3.connect(f"file:{db}?mode=ro",uri=True) as c:
                assert not c.execute("SELECT name FROM sqlite_master WHERE name='recommendation_cache'").fetchall()
            if mode in ("recommendation-create","recommendation-direct"):
                exported=d/(mode+"-playlist.xml")
                subprocess.run([str(ROOT/"target/debug/rockdock"),"export-xml",str(db),str(exported)],check=True)
                result=plistlib.loads(exported.read_bytes())
                playlist=next(p for p in result["Playlists"] if p["Name"]==("Mix fictif" if mode=="recommendation-create" else "After Midnight"))
                ids=[i["Track ID"] for i in playlist["Playlist Items"]]
                assert ids[0]==1 and set(ids)=={1,2,3,4} and len(ids)==4
        assert all(p.read_bytes()==v for p,v in old.items())
        print("Real native Qt offline recommendation preview and local playlist, order verified, all source bytes intact.")
if __name__=="__main__": main()
