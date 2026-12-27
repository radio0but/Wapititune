#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual offscreen native recommendation controls; exclusively silent fixtures.
Run in a no-network/no-audio-device sandbox. Needs integrated Qt+CLI binaries.
"""
import hashlib,json,os,plistlib,subprocess,tempfile
from pathlib import Path
from smoke import ROOT,BIN,fixture

def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def cmd(*args):
    return subprocess.run([str(ROOT/"target/debug/rockdock"),*map(str,args)],check=True,capture_output=True,text=True)
with tempfile.TemporaryDirectory(prefix="wapititune-device-qt-smoke-") as td:
    d=Path(td).resolve()
    (d/"synthetic-fixture.marker").write_text("Wapititune synthetic silence test only\n")
    target=d/"recommendation-target";target.mkdir()
    music=d/"source";music.mkdir()
    for i,(name,title) in enumerate((("a.wav","A first"),("b.wav","B second"),("c.wav","C third")),1):
        fixture(music/name,title,"Synthetic","Silent album",2001,i)
    old={p:sha(p) for p in music.iterdir()}
    owned=target/"owned.itl"
    cmd("create-itl-experimental",music,owned)
    # Baseline exact native projection; add A-B-A to verify it survives later.
    firstdb=d/"before.sqlite";cmd("import-itl-experimental",owned,firstdb)
    firstxml=d/"before.xml";cmd("export-xml",firstdb,firstxml)
    first=plistlib.loads(firstxml.read_bytes())
    ids={v["Name"]:v["Track ID"] for v in first["Tracks"].values()}
    edit=d/"edit.json";edit.write_text(json.dumps({"op":"create_playlist","name":"Old A-B-A","members":[ids["A first"],ids["B second"],ids["A first"]]}))
    cmd("itl-edit-copy",owned,sha(owned),edit)
    initial=sha(owned)
    config=d/"config";cache=d/"cache";runtime=d/"runtime";runtime.mkdir(mode=0o700);cache.mkdir(mode=0o700)
    env={k:v for k,v in os.environ.items() if not k.startswith("ROCKDOCK_QT_")}
    env.update({"HOME":str(d),"XDG_CONFIG_HOME":str(config),"XDG_CACHE_HOME":str(cache),"XDG_RUNTIME_DIR":str(runtime),
         "QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion",
         "ROCKDOCK_QT_CAPTURE_MODE":"native-recommendation-mock","ROCKDOCK_QT_CAPTURE":str(d/"capture.png"),
         "ROCKDOCK_QT_TEST_APPEND":str(target)})
    result=subprocess.run([str(BIN),str(owned)],env=env,capture_output=True,text=True,timeout=75)
    print(result.stdout,result.stderr)
    assert result.returncode==0,result.returncode
    assert sha(owned)!=initial
    historical=target/"historical.itl";historical.write_bytes(owned.read_bytes());historical_sha=sha(historical)
    historical_env=env|{"ROCKDOCK_QT_CAPTURE_MODE":"native-recommendation-readonly","ROCKDOCK_QT_CAPTURE":str(d/"historical.png"),"XDG_CONFIG_HOME":str(d/"historical-config")}
    read_only=subprocess.run([str(BIN),str(historical)],env=historical_env,capture_output=True,text=True,timeout=35)
    print(read_only.stdout,read_only.stderr)
    assert read_only.returncode==0 and sha(historical)==historical_sha and not historical.with_name(".historical.itl.wapititune-edit-owner.json").exists()
    marker=owned.with_name(".owned.itl.wapititune-edit-owner.json")
    assert marker.stat().st_mode&0o777==0o600 and json.loads(marker.read_text())["sha256"]==sha(owned)
    finaldb=d/"after.sqlite";cmd("import-itl-experimental",owned,finaldb)
    finalxml=d/"after.xml";cmd("export-xml",finaldb,finalxml)
    final=plistlib.loads(finalxml.read_bytes())
    assert {str(k):v["Persistent ID"] for k,v in first["Tracks"].items()}=={str(k):v["Persistent ID"] for k,v in final["Tracks"].items()}
    playlists={p["Name"]:[x["Track ID"] for x in p.get("Playlist Items",[])] for p in final["Playlists"]}
    assert playlists["Old A-B-A"]==[ids["A first"],ids["B second"],ids["A first"]]
    assert playlists["Synthetic reviewed recommendation"]==[ids["A first"],ids["C third"],ids["B second"]]
    for name,seed in (("Synthetic local recommendation","B second"),("C third","C third")):
        members=playlists[name]
        assert members[0]==ids[seed] and len(members)==3 and set(members)==set(ids.values())
    registry=config/"rockdock/native-recording-ids"
    assert registry.stat().st_mode&0o777==0o700
    files=list(registry.glob("*.json"));assert len(files)==1 and files[0].stat().st_mode&0o777==0o600
    data=json.loads(files[0].read_text());assert len(data["associations"])==3 and len(data["public_rankings"])==1
    assert all(sha(p)==h for p,h in old.items())
    print("Owned native ITL explicit MBIDs, mock online review, exact order, previous A-B-A, registry privacy and media hashes PASS")
