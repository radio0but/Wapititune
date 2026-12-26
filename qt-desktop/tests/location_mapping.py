#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Native Qt review/blocked/apply of historical paths. Presence fixtures are
plain sentinel bytes, not music. No explorer launched or physical device."""
import json, os, plistlib, sqlite3, subprocess, sys, tempfile
from pathlib import Path
from urllib.parse import unquote,urlsplit
from smoke import ROOT,BIN

def main():
    outdir=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else None
    with tempfile.TemporaryDirectory(prefix='rockdock-location-qt-') as td:
        d=Path(td);c=d/'Linux C';disk=d/'Linux D'
        (c/'André').mkdir(parents=True);disk.mkdir()
        paths=[c/'André/Chanson A.mp3',disk/'Second.wav',disk/'Mauvaise taille.wav',d/'Déjà local.wav']
        for p in paths:p.write_bytes(b'fictional presence sentinel')
        originals={p:p.read_bytes() for p in paths}
        xml=d/'history.xml';db=d/'catalog.sqlite'
        entries=[
            ('file://localhost/C:/Musique/Andr%C3%A9/Chanson%20A.mp3','Fictif A',len(originals[paths[0]])),
            ('file:///D:/Archive/Second.wav','Fictif B',len(originals[paths[1]])),
            ('C:/Musique/Absent.mp3','Absent',999),
            ('D:/Archive/Mauvaise taille.wav','Taille divergente',999),
            ('E:/Autre/Non associe.wav','Disque inconnu',0),
            (paths[3].as_uri(),'Déjà local',len(originals[paths[3]])),
            ('https://example.invalid/never-read.wav','URI distante',0),
        ]
        tracks={str(i):{"Track ID":i,"Persistent ID":f"{i:016X}","Name":name,"Artist":"Fictif","Location":uri,"Size":size}
            for i,(uri,name,size) in enumerate(entries,1)}
        xml.write_bytes(plistlib.dumps({"Library Persistent ID":"1234567890ABCDEF","Tracks":tracks,"Playlists":[
            {"Name":"Ma liste fictive","Playlist Persistent ID":"1234567890ABCDE0","Playlist Items":[{"Track ID":1},{"Track ID":2},{"Track ID":1}]}
        ]}))
        old_xml=xml.read_bytes();cli=ROOT/"target/debug/rockdock"
        subprocess.run([str(cli),"cache-build",str(xml),str(db)],check=True,stdout=subprocess.DEVNULL)
        before=db.read_bytes()
        good=[{"source":"C:/Musique","destination":str(c)},{"source":"D:/Archive","destination":str(disk)}]
        blocked=good+[{"source":"c:/MUSIQUE","destination":str(disk)}]
        invalid=[{"source":"relative/not-a-root","destination":str(c)}]
        env=os.environ|{"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion",
            "XDG_CONFIG_HOME":str(d/"config")}
        for mode in ("location-preview","location-blocked","location-edit","location-clipboard","location-keyboard","location-error","location-small","location-apply","location-undo"):
            report=d/(mode+".json");cap=(outdir or d)/(mode+".png");assert not cap.exists()
            try:
                result=subprocess.run([str(BIN),str(db)],env=env|{"ROCKDOCK_QT_CAPTURE_MODE":mode,"ROCKDOCK_QT_CAPTURE":str(cap),
                    "ROCKDOCK_QT_TEST_LOCATION_RULES":json.dumps(blocked if mode=="location-blocked" else invalid if mode=="location-error" else good),"ROCKDOCK_QT_TEST_EXPORT":str(report)},
                    capture_output=True,text=True,timeout=20)
            except subprocess.TimeoutExpired as e:
                print(mode,"timeout",e.stdout,e.stderr);raise
            print(result.stdout,result.stderr);assert result.returncode==0,(mode,result.returncode)
            assert cap.stat().st_size>5000
            if mode not in ("location-apply","location-undo"):assert db.read_bytes()==before
            if mode in ("location-preview","location-small"):
                saved=json.loads(report.read_text())
                assert len(saved["rows"])==7 and saved["summary"]["eligible"]==2
                assert report.stat().st_mode&0o777==0o600
            if mode=="location-apply":
                with sqlite3.connect(f"file:{db}?mode=ro",uri=True) as conn:
                    rows={int(i):json.loads(v) for i,v in conn.execute("SELECT track_id,raw FROM tracks")}
                for i,p in [(1,paths[0]),(2,paths[1])]:
                    assert Path(unquote(urlsplit(rows[i]["Location"]).path))==p
                    assert rows[i]["RockDock Original Location"]==entries[i-1][0] and rows[i]["RockDock Managed Copy"] is False
                for i in range(3,8):assert rows[i]["Location"]==entries[i-1][0]
        with sqlite3.connect(f"file:{db}?mode=ro",uri=True) as conn:
            rows={int(i):json.loads(v) for i,v in conn.execute("SELECT track_id,raw FROM tracks")}
            members=[i for(i,) in conn.execute("SELECT track_id FROM playlist_items ORDER BY position")]
        for i in range(1,8):
            assert rows[i]["Location"]==entries[i-1][0]
            assert "RockDock Original Location" not in rows[i] and "RockDock Managed Copy" not in rows[i]
        assert members==[1,2,1] or members==["1","2","1"],members
        assert old_xml==xml.read_bytes() and all(p.read_bytes()==b for p,b in originals.items())
        print("Actual Qt: multi-rules, bounded preview, private report, blocked ambiguity and invalid rule, edit invalidates, explicit local clipboard, Tab and Esc, explicit association/undo via actual mouse clicks; XML and sentinel bytes unchanged.")
if __name__=="__main__":main()
