#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Real Qt directory confirmation: a highlighted child contains one song,
while the currently displayed parent contains three. Correction is explicit.
"""
import json,os,plistlib,sqlite3,subprocess,sys,tempfile
from pathlib import Path
from smoke import ROOT,BIN,fixture
def main():
    destination=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else None
    with tempfile.TemporaryDirectory(prefix="rockdock-folder-choice-") as td:
        d=Path(td);parent=d/"Music";child=parent/"First artist";other=parent/"Second artist"
        child.mkdir(parents=True);other.mkdir()
        fixture(child/"1.wav","Fictional one","Artist one","Album",2001,1)
        fixture(other/"2.wav","Fictional two","Artist two","Album",2001,2)
        fixture(other/"3.wav","Fictional three","Artist two","Album",2001,3)
        before={p:p.read_bytes() for p in parent.rglob("*.wav")}
        empty=d/"initial.xml"
        empty.write_bytes(plistlib.dumps({"Library Persistent ID":"0123456789ABCDEF","Tracks":{"1":{"Track ID":1,"Persistent ID":"0000000000000001","Name":"Initial fictional song"}},"Playlists":[]}))
        for mode in ["folder-source-selection","folder-source-import"]:
            start=d/(mode+"-initial.sqlite");result=d/(mode+"-result.sqlite")
            png=destination/(mode+".png") if destination else d/(mode+".png")
            env=os.environ|{"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","XDG_CONFIG_HOME":str(d/"config"),
                "ROCKDOCK_QT_TEST_SOURCE":str(parent),"ROCKDOCK_QT_TEST_XML":str(empty),"ROCKDOCK_QT_TEST_DEST":str(start),
                "ROCKDOCK_QT_CAPTURE_MODE":mode,"ROCKDOCK_QT_CAPTURE":str(png),"ROCKDOCK_QT_FOLDER_CHOICE":json.dumps({"parent":str(parent),"child":str(child),"dest":str(result),"expected":3})}
            p=subprocess.run([str(BIN)],env=env,text=True,capture_output=True,timeout=20)
            assert p.returncode==0,(mode,p.returncode,p.stdout,p.stderr)
            assert png.stat().st_size>5000
            if mode=="folder-source-import":
                with sqlite3.connect(f"file:{result}?mode=ro",uri=True) as c:
                    assert c.execute("SELECT COUNT(*) FROM tracks").fetchone()==(3,)
                    assert "Music/First" not in json.loads(c.execute("SELECT value FROM metadata WHERE key='library_metadata'").fetchone()[0])["Music Folder"]
            else:assert not result.exists()
        assert all(p.read_bytes()==data for p,data in before.items())
        print("Actual Qt displayed source correction chooses parent; recursive import finds all 3, original audio bytes unchanged.")
if __name__=="__main__":main()
