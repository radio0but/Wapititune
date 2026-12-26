#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual Qt MIME URL enter/leave/drop: mixed recursive folder + file,
reference and organized copy preferences. No audio playback or physical UI."""
import json,os,plistlib,sqlite3,subprocess,sys,tempfile
from pathlib import Path
from smoke import ROOT,BIN,fixture
def main():
    capture_dir=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else None
    for copied in (False,True):
        with tempfile.TemporaryDirectory(prefix="rockdock-external-drop-") as td:
            d=Path(td);source=d/"music";source.mkdir()
            nested=source/"folder"/"artist"/"album";nested.mkdir(parents=True)
            initial=source/"initial.wav";one=nested/"1.wav";two=nested/"2.wav";three=source/"3.wav"
            for i,p in enumerate([initial,one,two,three],1):fixture(p,f"Fictional {i}",f"Artist {i}","Album",2001,i)
            before={p:p.read_bytes() for p in source.rglob("*.wav")}
            xml=d/"initial.xml"
            xml.write_bytes(plistlib.dumps({"Library Persistent ID":"0123456789ABCDEF","Tracks":{"1":{"Track ID":1,"Persistent ID":"0000000000000001","Name":"Initial","Location":initial.as_uri()}},"Playlists":[]}))
            prefs=d/"config"/"rockdock";prefs.mkdir(parents=True)
            media=d/"media";media.mkdir()
            (prefs/"settings.json").write_text(json.dumps({"version":1,"copy_files":copied,"media_parent":str(media),"media_name":"RockDock Media","library_name":"Drop test"}))
            db=d/"catalog.sqlite"
            png=(capture_dir/("drop-copy.png" if copied else "drop-reference.png")) if capture_dir else d/"capture.png"
            env=os.environ|{"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","XDG_CONFIG_HOME":str(d/"config"),
              "ROCKDOCK_QT_TEST_SOURCE":str(source),"ROCKDOCK_QT_TEST_XML":str(xml),"ROCKDOCK_QT_TEST_DEST":str(db),
              "ROCKDOCK_QT_CAPTURE_MODE":"external-drop","ROCKDOCK_QT_CAPTURE":str(png),
              "ROCKDOCK_QT_DROP_PAYLOAD":json.dumps([(source/"folder").as_uri(),three.as_uri(),one.as_uri()])}
            out=subprocess.run([str(BIN)],env=env,text=True,capture_output=True,timeout=25)
            assert out.returncode==0,(copied,out.returncode,out.stdout,out.stderr)
            assert png.stat().st_size>5000
            with sqlite3.connect(f"file:{db}?mode=ro",uri=True) as c:
                assert c.execute("SELECT COUNT(*) FROM tracks").fetchone()==(4,)
                raw=[json.loads(r[0]) for r in c.execute("SELECT raw FROM tracks WHERE track_id!='1'")]
                if copied:
                    assert all("RockDock%20Media" in t["Location"] and t["RockDock Original Location"] for t in raw)
                    outputs=list((media/"RockDock Media").rglob("*.wav"))
                    assert len(outputs)==3 and sorted(p.read_bytes() for p in outputs)==sorted(before[p] for p in [one,two,three])
                else:
                    assert not (media/"RockDock Media").exists()
                    assert {t["Location"].replace("file://localhost","file://") for t in raw}=={p.as_uri() for p in [one,two,three]}
            assert all(p.read_bytes()==contents for p,contents in before.items())
            print("Qt MIME mixed drop:", "copy" if copied else "reference", "3 new tracks; no import on hover; originals unchanged")
if __name__=="__main__":main()
