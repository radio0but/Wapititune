#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual offscreen opt-in AI helper; synthetic local data only, no network."""
import hashlib,json,os,plistlib,subprocess,tempfile
from pathlib import Path
from smoke import ROOT,BIN,fixture
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def cmd(*args):
    return subprocess.run([str(ROOT/"target/debug/rockdock"),*map(str,args)],check=True,capture_output=True,text=True)
with tempfile.TemporaryDirectory(prefix="wapititune-device-qt-smoke-") as td:
    d=Path(td).resolve();(d/"synthetic-fixture.marker").write_text("Wapititune synthetic silence test only\n")
    target=d/"ai-target";target.mkdir();music=d/"source";music.mkdir()
    for i,(name,title) in enumerate((("a.wav","A first"),("b.wav","B second"),("c.wav","C third")),1):
        fixture(music/name,title,"Synthetic","Silent album",2001,i)
    source={p:sha(p) for p in music.iterdir()}
    owned=target/"owned.itl";cmd("create-itl-experimental",music,owned)
    firstdb=d/"before.sqlite";cmd("import-itl-experimental",owned,firstdb)
    firstxml=d/"before.xml";cmd("export-xml",firstdb,firstxml)
    first=plistlib.loads(firstxml.read_bytes())
    ids={v["Name"]:v["Track ID"] for v in first["Tracks"].values()}
    historical=target/"historical.itl";historical.write_bytes(owned.read_bytes());initial=sha(owned)
    marker=owned.with_name(".owned.itl.wapititune-edit-owner.json");marker_before=sha(marker)
    (d/"runtime").mkdir(mode=0o700);(d/"cache").mkdir(mode=0o700)
    env=os.environ|{"HOME":str(d),"XDG_CONFIG_HOME":str(d/"config"),"XDG_CACHE_HOME":str(d/"cache"),"XDG_RUNTIME_DIR":str(d/"runtime"),"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion","ROCKDOCK_QT_CAPTURE_MODE":"ai-help","ROCKDOCK_QT_CAPTURE":str(d/"capture.png"),"ROCKDOCK_QT_TEST_APPEND":str(target)}
    for lib in (historical,owned):
        result=subprocess.run([str(BIN),str(lib)],env=env|{"ROCKDOCK_QT_FOLDER_CHOICE":json.dumps({"persisted":lib==owned})},capture_output=True,text=True,timeout=45)
        print(result.stdout,result.stderr);assert result.returncode==0,(lib.name,result.returncode)
        assert json.loads((d/"config/rockdock/settings.json").read_text())["ai_help_opt_in"] is True
        if lib==historical:assert sha(owned)==initial and sha(marker)==marker_before
    assert sha(historical)==initial and not historical.with_name(".historical.itl.wapititune-edit-owner.json").exists()
    assert json.loads(marker.read_text())["sha256"]==sha(owned)!=initial
    finaldb=d/"after.sqlite";cmd("import-itl-experimental",owned,finaldb)
    finalxml=d/"after.xml";cmd("export-xml",finaldb,finalxml)
    final=plistlib.loads(finalxml.read_bytes())
    assert first["Tracks"]==final["Tracks"]
    matches=[p for p in final["Playlists"] if p["Name"]=="Synthetic AI playlist"]
    assert len(matches)==1
    assert [m["Track ID"] for m in matches[0]["Playlist Items"]]==[ids["C third"],ids["A first"],ids["C third"]]
    assert all(sha(p)==h for p,h in source.items())
    assert any(sha(p)==initial for p in target.glob(".wapititune-edit-backup-*.itl"))
    print("Aide IA actual native and historical gate, confirmed repeated order, exact sources and backup PASS")
