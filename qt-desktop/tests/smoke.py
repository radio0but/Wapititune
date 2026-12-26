#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Offscreen integration test for native Qt folder import using silence only.

Usage: python3 qt-desktop/tests/smoke.py [capture.png]
"""
import os
from pathlib import Path
import sqlite3
import struct
import subprocess
import sys
import tempfile

ROOT = Path(__file__).resolve().parents[2]
BIN = ROOT / "qt-desktop/target/debug/rockdock-qt"


def riff_chunk(key, body):
    return key + struct.pack("<I", len(body)) + body + b"\0" * (len(body) % 2)


def fixture(path, title, artist, album, year, track):
    rate = 8000
    fmt = struct.pack("<HHIIHH", 1, 1, rate, rate * 2, 2, 16)
    tags = b"INFO"
    for key, value in ((b"INAM", title), (b"IART", artist), (b"IPRD", album),
                       (b"ICRD", str(year)), (b"ITRK", str(track)), (b"IGNR", "Rock")):
        tags += riff_chunk(key, value.encode() + b"\0")
    data = b"WAVE" + riff_chunk(b"fmt ", fmt) + riff_chunk(b"LIST", tags) + riff_chunk(b"data", b"\0" * 48000)
    path.write_bytes(b"RIFF" + struct.pack("<I", len(data)) + data)


def main():
    with tempfile.TemporaryDirectory(prefix="rockdock-qt-folder-smoke-") as td:
        temp = Path(td)
        music = temp / "music"
        music.mkdir()
        albums = [
            ("Les Lanternes", "Route de minuit", 1978, ["Plein phare", "La route de minuit", "Dernier virage", "Néon dans la pluie"]),
            ("Copper Canyon", "Dust & Echoes", 1982, ["Roadside Echo", "Silver Highway", "At the Crossroads", "Morning Engine"]),
            ("Electric Pines", "Northbound", 1991, ["Northern Signal", "Blue Mountain", "Open Road", "After the Storm"]),
        ]
        itl_tracks=[]
        for artist, album, year, names in albums:
            directory = music / artist / album
            directory.mkdir(parents=True)
            for i, title in enumerate(names, 1):
                fixture(directory / f"{i}.wav", title, artist, album, year, i)
                itl_tracks.append((len(itl_tracks)+1,title,artist,album,f"C:/Music/{artist}/{album}/{i}.wav"))
        count=12
        if os.environ.get("ROCKDOCK_QT_CAPTURE_MODE") in ("queue-pages","keyboard-pages","shuffle-pages"):
            count=104
            directory=music/"Test Artist"/"Large fictional album"
            directory.mkdir(parents=True)
            for i in range(1,93):
                fixture(directory/f"{i}.wav",f"Fictional track {i:03}","Test Artist","Large fictional album",2020,i)
        (music / "corrupt.mp3").write_bytes(b"corrupt synthetic")
        os.symlink(music, music / "loop")
        digest_source = {p: p.read_bytes() for p in music.rglob("*.wav")}
        capture = Path(sys.argv[1]).resolve() if len(sys.argv) > 1 else temp / "capture.png"
        if capture.exists():
            raise RuntimeError("Capture destination already exists")
        db = temp / "catalog.sqlite"
        env = os.environ | {
            "QT_QPA_PLATFORM": "offscreen",
            "XDG_CONFIG_HOME": str(temp / "config"),
            "QT_QUICK_BACKEND": "software",
            "QT_QUICK_CONTROLS_STYLE": "Fusion",
            "ROCKDOCK_QT_TEST_SOURCE": str(music),
            "ROCKDOCK_QT_TEST_DEST": str(db),
            "ROCKDOCK_QT_CAPTURE": str(capture),
            "ROCKDOCK_QT_PLAYBACK_TEST": os.environ.get("ROCKDOCK_QT_PLAYBACK_TEST","0"),
            "ROCKDOCK_QT_PLAYLIST_TEST": os.environ.get("ROCKDOCK_QT_PLAYLIST_TEST","0"),
            "ROCKDOCK_QT_FACET_TEST": os.environ.get("ROCKDOCK_QT_FACET_TEST","0"),
            "ROCKDOCK_QT_CAPTURE_MODE": os.environ.get("ROCKDOCK_QT_CAPTURE_MODE",""),
        }
        if env["ROCKDOCK_QT_CAPTURE_MODE"]=="xml-map":
            import plistlib,datetime
            xml=temp/"mapped.xml"
            tracks={}
            for i,title,artist,album,loc in itl_tracks:
                tracks[str(i)]={"Track ID":i,"Persistent ID":f"{i:016X}","Name":title,"Artist":artist,"Album":album,
                    "Location":"file://localhost/"+loc.replace(" ","%20"),"Total Time":3000,
                    "Date Added":datetime.datetime(2010,7,1,12,30)}
            xml.write_bytes(plistlib.dumps({"Library Persistent ID":"0000000000000001","Tracks":tracks,
                "Playlists":[{"Name":"Music","Playlist Persistent ID":"0000000000000002","Master":True,"Playlist Items":[{"Track ID":i}for i in range(1,13)]}]}))
            xml_before=xml.read_bytes()
            env["ROCKDOCK_QT_TEST_XML"]=str(xml);env["ROCKDOCK_QT_TEST_XML_OLD"]="C:/Music";env["ROCKDOCK_QT_TEST_XML_NEW"]=str(music)
        expected_members=count
        if env["ROCKDOCK_QT_CAPTURE_MODE"] in ("playlist-merge-blocked","playlist-merge-replay"):
            import plistlib
            hostxml=temp/"host.xml";transfer=temp/"transfer.xml"
            library_pid="1122334455667788"
            tracks={}
            for i,title,artist,album,loc in itl_tracks:
                media=music/artist/album/Path(loc).name
                tracks[str(i)]={"Track ID":i,"Persistent ID":f"{i:016X}","Name":title,"Artist":artist,"Album":album,"Location":media.as_uri(),"Total Time":3000}
            host={"Library Persistent ID":library_pid,"Tracks":tracks,"Playlists":[
                {"Name":"Import test","Playlist Persistent ID":"0000000000000A01","Playlist Items":[{"Track ID":2}]},
                {"Name":"Library","Master":True,"Playlist Persistent ID":"0000000000000A02","Playlist Items":[{"Track ID":i}for i in range(1,13)]}]}
            transfer_tracks={"101":dict(tracks["1"],**{"Track ID":101}),"105":dict(tracks["5"],**{"Track ID":105})}
            if env["ROCKDOCK_QT_CAPTURE_MODE"]=="playlist-merge-blocked":
                transfer_tracks["105"]["Persistent ID"]="000000000000FFFF"
            source={"Library Persistent ID":library_pid,"Tracks":transfer_tracks,"Playlists":[
                {"Name":"Import test","Playlist Persistent ID":"0000000000000A03","Playlist Items":[{"Track ID":101},{"Track ID":105},{"Track ID":101}]}]}
            hostxml.write_bytes(plistlib.dumps(host));transfer.write_bytes(plistlib.dumps(source))
            host_before=hostxml.read_bytes();transfer_before=transfer.read_bytes()
            env["ROCKDOCK_QT_TEST_XML"]=str(hostxml);env["ROCKDOCK_QT_TEST_PLAYLIST_XML"]=str(transfer)
            expected_members=13 if env["ROCKDOCK_QT_CAPTURE_MODE"]=="playlist-merge-blocked" else 16
        if env["ROCKDOCK_QT_CAPTURE_MODE"] in ("playlist-tree","imported-edit","playlist-occurrence","local-folders"):
            import plistlib
            xml=temp/"nested.xml"
            tracks={}
            for i,title,artist,album,loc in itl_tracks:
                media=music/artist/album/Path(loc).name
                tracks[str(i)]={"Track ID":i,"Name":title,"Artist":artist,"Album":album,"Location":media.as_uri(),"Total Time":3000}
            playlists=[
                {"Name":"Road mix","Playlist Persistent ID":"LEAF","Parent Persistent ID":"INNER","Playlist Items":[{"Track ID":2,"Original Field":"First"},{"Track ID":1},{"Track ID":2,"Original Field":"Repeat"}]},
                {"Name":"Rock folder","Playlist Persistent ID":"INNER","Parent Persistent ID":"OUTER","Folder":True},
                {"Name":"Family collection","Playlist Persistent ID":"OUTER","Folder":True},
                {"Name":"Orphan mix","Playlist Persistent ID":"ORPHAN","Parent Persistent ID":"UNKNOWN","Playlist Items":[]},
                {"Name":"Music","Playlist Persistent ID":"MASTER","Master":True,"Playlist Items":[{"Track ID":i}for i in range(1,13)]},
            ]
            xml.write_bytes(plistlib.dumps({"Library Persistent ID":"TEST","Tracks":tracks,"Playlists":playlists}))
            env["ROCKDOCK_QT_TEST_XML"]=str(xml)
            expected_members=15
        if env["ROCKDOCK_QT_CAPTURE_MODE"] in ("iossnapshot","iosreview"):
            from ios_fixture import make_fixture
            native_db=temp/"synthetic-MediaLibrary.sqlitedb"
            fixture_connection=make_fixture(native_db,env["ROCKDOCK_QT_CAPTURE_MODE"]=="iossnapshot")
            native_wal=Path(str(native_db)+"-wal")
            snapshot_before=(native_db.read_bytes(),native_wal.read_bytes())
            env["ROCKDOCK_QT_TEST_IOS_DB"]=str(native_db)
            env["ROCKDOCK_QT_TEST_IOS_WAL"]=str(native_wal)
            if env["ROCKDOCK_QT_CAPTURE_MODE"] in ("sidecar","playlist-art","playlist-art-small"):
                assert all(p.read_bytes()==data for p,data in sidecar_before.items())
                assert conn.execute("SELECT COUNT(*) FROM artwork_links").fetchone()[0]==0
            if env["ROCKDOCK_QT_CAPTURE_MODE"]=="xml-map":
                import json
                raws=[json.loads(row[0])for row in conn.execute("SELECT raw FROM tracks")]
                assert all(str(music) in raw["Location"] and "C:/Music" in raw["RockDock Original Location"] and raw["Date Added"]["value"]=="2010-07-01T12:30:00Z" for raw in raws)
                assert xml.read_bytes()==xml_before
            if env["ROCKDOCK_QT_CAPTURE_MODE"] in ("playlist-merge-blocked","playlist-merge-replay"):
                import json
                assert hostxml.read_bytes()==host_before and transfer.read_bytes()==transfer_before
                if env["ROCKDOCK_QT_CAPTURE_MODE"]=="playlist-merge-blocked":
                    assert conn.execute("SELECT count(*) FROM playlists").fetchone()[0]==2
                    assert conn.execute("SELECT count(*) FROM sqlite_master WHERE name='xml_playlist_imports'").fetchone()[0]==0
                else:
                    assert conn.execute("SELECT count(*) FROM playlists").fetchone()[0]==3
                    ordinal,source=conn.execute("SELECT ordinal,source_json FROM xml_playlist_imports").fetchone()
                    assert json.loads(source)["Playlists"][0]["Playlist Items"]==[{"Track ID":101},{"Track ID":105},{"Track ID":101}]
                    assert [r[0] for r in conn.execute("SELECT track_id FROM playlist_items WHERE playlist_ordinal=? ORDER BY position",(ordinal,))]==["1","5","1"]
            if env["ROCKDOCK_QT_CAPTURE_MODE"]=="column-options":
                import json
                layout=json.loads((temp/"config/rockdock/settings.json").read_text())["table_layout"]
                assert "composer" not in layout["hidden"] and layout["order"].index("composer")==10
                assert conn.execute("SELECT count(*) FROM tracks WHERE json_extract(raw,'$.Composer')='Compositeur fictif'").fetchone()[0]==1
            if env["ROCKDOCK_QT_CAPTURE_MODE"]=="smart-list":
                import json
                row=conn.execute("SELECT name,items,smart_rules,revision FROM local_playlist_versions ORDER BY revision DESC LIMIT 1").fetchone()
                assert row[0]=="Copper selection" and json.loads(row[1])==[] and row[3]==3
                rules=json.loads(row[2])
                assert rules["match_all"] and rules["rules"]==[{"field":"artist","operator":"contains","value":"Copper"},{"field":"year","operator":"at_least","value":1980}]
            if env["ROCKDOCK_QT_CAPTURE_MODE"]=="local-folders":
                import json
                rows=conn.execute("SELECT v.name,v.folder,v.parent_id,v.items FROM local_playlist_versions v JOIN (SELECT id,MAX(revision) rev FROM local_playlist_versions GROUP BY id) x ON v.id=x.id AND v.revision=x.rev ORDER BY v.id").fetchall()
                assert len(rows)==3 and rows[0][0:3]==("My local collection",1,"") and rows[1][0:2]==("Rock subfolder",1)
                assert rows[2][0:2]==("Local repeats",0) and json.loads(rows[2][3])==["1","1"]
                original=json.loads(conn.execute("SELECT raw FROM playlists WHERE ordinal=0").fetchone()[0])
                moved=json.loads(conn.execute("SELECT raw FROM imported_playlist_versions WHERE ordinal=0 ORDER BY revision DESC LIMIT 1").fetchone()[0])
                assert original["Parent Persistent ID"]=="INNER" and moved["Parent Persistent ID"]==rows[2][2]
                assert moved["Playlist Persistent ID"]==original["Playlist Persistent ID"] and moved["Playlist Items"]==original["Playlist Items"]
            if env["ROCKDOCK_QT_CAPTURE_MODE"]=="playlist-occurrence":
                import json
                original=json.loads(conn.execute("SELECT raw FROM playlists WHERE ordinal=0").fetchone()[0])
                effective=json.loads(conn.execute("SELECT raw FROM imported_playlist_versions WHERE ordinal=0 ORDER BY revision DESC LIMIT 1").fetchone()[0])
                assert original==effective
                assert original["Playlist Items"][0]["Original Field"]=="First" and original["Playlist Items"][2]["Original Field"]=="Repeat"
                assert json.loads(conn.execute("SELECT items FROM local_playlist_versions ORDER BY revision DESC LIMIT 1").fetchone()[0])==["2","2"]
            if env["ROCKDOCK_QT_CAPTURE_MODE"]=="imported-edit":
                import json
                original=json.loads(conn.execute("SELECT raw FROM playlists WHERE ordinal=0").fetchone()[0])
                assert original["Name"]=="Road mix" and original["Playlist Persistent ID"]=="LEAF" and len(original["Playlist Items"])==3
                revision,deleted=conn.execute("SELECT raw,deleted FROM imported_playlist_versions WHERE ordinal=0 ORDER BY revision DESC LIMIT 1").fetchone()
                effective=json.loads(revision)
                assert deleted==0 and effective["Playlist Persistent ID"]=="LEAF" and effective["Parent Persistent ID"]=="INNER"
                assert effective["Name"]=="Road mix revised" and [x["Track ID"] for x in effective["Playlist Items"]]==[2,2,1,2,3]
                assert effective["Playlist Items"][1]["Original Field"]=="First" and effective["Playlist Items"][3]["Original Field"]=="Repeat"
            if env["ROCKDOCK_QT_CAPTURE_MODE"]=="iosreview":
                import plistlib
                xml=temp/"host.xml"
                tracks={}
                for i,title,artist,album,loc in itl_tracks:
                    if i==1:title,artist,album="Route de nuit","Groupe fictif","Album fictif"
                    if i==2:title,artist,album="Virage nord","Groupe fictif","Album fictif"
                    pid={1:"FFFFFFFFFFFFFFFF",2:"000000000000002A"}.get(i,f"{100+i:016X}")
                    tracks[str(i)]={"Track ID":i,"Persistent ID":pid,"Name":title,"Artist":artist,"Album":album,"Total Time":3000}
                xml.write_bytes(plistlib.dumps({"Library Persistent ID":"0011223344556677","Tracks":tracks,"Playlists":[{"Name":"Source","Playlist Persistent ID":"0011","Playlist Items":[{"Track ID":i}for i in range(1,13)]}]}))
                env["ROCKDOCK_QT_TEST_XML"]=str(xml)

        if env["ROCKDOCK_QT_CAPTURE_MODE"]=="tagcopy":
            env["ROCKDOCK_QT_TEST_TAG_DEST"]=str(temp/"tagged.wav")
        if env["ROCKDOCK_QT_CAPTURE_MODE"] in ("artwork","thumb","toolbar-art","toolbar-art-small","sidecar","playlist-art","playlist-art-small"):
            import zlib
            # Original generated geometric illustration, not album artwork.
            n=280
            shape=os.environ.get("ROCKDOCK_QT_TEST_COVER_SHAPE","square")
            w,h=(480,280) if shape=="wide" else ((280,480) if shape=="tall" else (280,280))
            def png_chunk(t,d):
                return struct.pack(">I",len(d))+t+d+struct.pack(">I",zlib.crc32(t+d)&0xffffffff)
            lines=[]
            for y in range(h):
                row=bytearray([0])
                for x in range(w):
                    r=((x-w/2)**2+(y-h/2)**2)**.5
                    col=(30,49,65) if r>100 else ((232,170,74) if r>65 else (52,112,142))
                    if abs((x-w/2)-(y-h/2))<10:col=(238,228,208)
                    if abs(x-w/2)>n/2 or abs(y-h/2)>n/2:col=(255,0,0)
                    row.extend(col)
                lines.append(row)
            cover=temp/"synthetic-cover.png"
            cover.write_bytes(b"\x89PNG\r\n\x1a\n"+png_chunk(b"IHDR",struct.pack(">IIBBBBB",w,h,8,2,0,0,0))+png_chunk(b"IDAT",zlib.compress(b"".join(lines)))+png_chunk(b"IEND",b""))
            env["ROCKDOCK_QT_TEST_COVER"]=str(cover)
            if env["ROCKDOCK_QT_CAPTURE_MODE"] in ("sidecar","playlist-art","playlist-art-small"):
                sidecar_before={}
                for k,((artist,album,year,names),name) in enumerate(zip(albums,["cover.png","Folder.PNG","album.png"])):
                    destination=music/artist/album/name
                    if env["ROCKDOCK_QT_CAPTURE_MODE"]=="sidecar":
                        destination.write_bytes(cover.read_bytes())
                    else:
                        palettes=[((30,49,65),(232,170,74),(52,112,142)),((59,27,68),(224,117,97),(93,150,126)),((48,82,39),(228,218,131),(95,136,173))]
                        base,bright,accent=palettes[k]
                        pixels=[]
                        for y in range(128):
                            row=bytearray([0])
                            for x in range(128):
                                r=((x-64)**2+(y-64)**2)**.5
                                color=base if r>48 else bright if r>30 else accent
                                if abs((x-64)-(y-64))<5:color=(225,225,220)
                                row.extend(color)
                            pixels.append(row)
                        destination.write_bytes(b"\x89PNG\r\n\x1a\n"+png_chunk(b"IHDR",struct.pack(">IIBBBBB",128,128,8,2,0,0,0))+png_chunk(b"IDAT",zlib.compress(b"".join(pixels)))+png_chunk(b"IEND",b""))
                    sidecar_before[destination]=destination.read_bytes()

        itl_test=os.environ.get("ROCKDOCK_QT_ITL_TEST")=="1"
        if itl_test:
            sys.path.insert(0,str(ROOT/"tests"))
            from synthetic_itl import make_fixture
            fixture_path=temp/"synthetic.itl"
            fixture_path.write_bytes(make_fixture(itl_tracks,[2,1,2]+list(range(4,13))))
            itl_before=fixture_path.read_bytes()
            env["ROCKDOCK_QT_TEST_ITL"]=str(fixture_path)
            env["ROCKDOCK_QT_TEST_ITL_OLD"]="C:/Music"
            env["ROCKDOCK_QT_TEST_ITL_NEW"]=str(music)
        managed=os.environ.get("ROCKDOCK_QT_MANAGED_TEST")=="1"
        if managed:
            env["ROCKDOCK_QT_TEST_MEDIA"]=str(temp/"RockDock Media")
        try:
            out = subprocess.run([str(BIN)], env=env, capture_output=True, text=True, timeout=25)
        except subprocess.TimeoutExpired as exc:
            print("Timed out; stdout/stderr:", exc.stdout, exc.stderr)
            raise
        print(out.stdout)
        print(out.stderr)
        assert out.returncode == 0, out.returncode
        assert capture.is_file() and capture.stat().st_size > 5000, "No rendered Qt capture"
        if env["ROCKDOCK_QT_CAPTURE_MODE"] in ("iossnapshot","iosreview"):
            assert snapshot_before==(native_db.read_bytes(),native_wal.read_bytes())
            fixture_connection.close()
        if env["ROCKDOCK_QT_CAPTURE_MODE"]=="tagcopy":
            assert (temp/"tagged.wav").is_file()
            assert (temp/"tagged.wav").stat().st_size>48000
        with sqlite3.connect(f"file:{db}?mode=ro", uri=True) as conn:
            assert conn.execute("SELECT COUNT(*) FROM tracks").fetchone()[0] == count
            assert conn.execute("SELECT COUNT(*) FROM playlist_items").fetchone()[0] == expected_members
            assert conn.execute("SELECT title FROM tracks WHERE title='Silver Highway'").fetchone()[0] == "Silver Highway"
            if env["ROCKDOCK_QT_CAPTURE_MODE"]=="iosreview":
                import json
                assert json.loads(conn.execute("SELECT items FROM local_playlist_versions ORDER BY revision DESC LIMIT 1").fetchone()[0])==["2","1","2","1"]
            if itl_test:
                import json
                raws=[json.loads(r[0]) for r in conn.execute("SELECT raw FROM tracks")]
                assert all("C:/Music" in t["RockDock Original Location"] and str(music) in t["Location"] for t in raws)
                values=[r[0] for r in conn.execute("SELECT track_id FROM playlist_items ORDER BY position")]
                assert values[:3]==["2","1","2"]
                assert fixture_path.read_bytes()==itl_before
            if managed:
                import json
                raws=[json.loads(r[0]) for r in conn.execute("SELECT raw FROM tracks")]
                assert all("RockDock%20Media" in t["Location"] and t["RockDock Original Location"] for t in raws)
                outputs=list((temp/"RockDock Media").rglob("*.wav"))
                assert len(outputs)==12
                assert sorted(p.read_bytes() for p in outputs)==sorted(digest_source.values())
            else:
                assert not (temp/"RockDock Media").exists()
            if os.environ.get("ROCKDOCK_QT_PLAYLIST_TEST")=="1":
                record=conn.execute("SELECT name,deleted,items FROM local_playlist_versions ORDER BY revision DESC LIMIT 1").fetchone()
                assert record[0]=="Fictional edited mix" and record[1]==0
                import json
                members=json.loads(record[2])
                assert len(members)==3 and members[0]!=members[1] and members[1]==members[2]
        assert all(p.read_bytes() == contents for p, contents in digest_source.items()), "Source audio changed"
        import json
        prefs=json.loads((temp/"config/rockdock/settings.json").read_text())
        assert prefs["last_catalog"]==str(db) and prefs["copy_files"] is False
        print("Native Qt folder scan, catalog display, real offscreen capture, source unchanged: OK")


if __name__ == "__main__":
    main()
