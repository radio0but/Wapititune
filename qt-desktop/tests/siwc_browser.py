#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual offscreen opt-in AI helper; synthetic local data only, no network."""
import hashlib,json,os,plistlib,subprocess,tempfile,shutil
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
    env=os.environ|{"HOME":str(d),"XDG_CONFIG_HOME":str(d/"config"),"XDG_CACHE_HOME":str(d/"cache"),"XDG_RUNTIME_DIR":str(d/"runtime"),"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion","ROCKDOCK_QT_CAPTURE_MODE":"siwc-browser","ROCKDOCK_QT_CAPTURE":str(d/"capture.png"),"ROCKDOCK_QT_TEST_APPEND":str(target)}
    preview=os.environ.get("WAPITITUNE_CENTRAL_AI_CAPTURE")
    review=os.environ.get("WAPITITUNE_AI_MODAL_TEST")=="1"
    if preview: env["ROCKDOCK_QT_FOLDER_CHOICE"]=json.dumps({"preview":True})
    if review: env["ROCKDOCK_QT_FOLDER_CHOICE"]=json.dumps({"review":True,"ids":[str(ids[t]) for t in ("A first","B second","C third")]})
    result=subprocess.run([str(BIN),str(owned)],env=env,capture_output=True,text=True,timeout=45)
    assert result.returncode==0,(result.returncode,result.stderr)
    assert "SIWC_BROWSER_LOCAL_ONLY_PASS" in result.stderr
    if review:
        assert "SIWC_PLAYLIST_MODAL_PASS" in result.stderr
        assert sha(owned)!=initial and sha(historical)==initial
        afterdb=d/"after.sqlite";cmd("import-itl-experimental",owned,afterdb)
        afterxml=d/"after.xml";cmd("export-xml",afterdb,afterxml)
        after=plistlib.loads(afterxml.read_bytes())
        p=[p for p in after["Playlists"] if p.get("Name")=="Confirmation synthétique"]
        assert len(p)==1 and [i["Track ID"] for i in p[0]["Playlist Items"]]==[ids["C third"],ids["A first"]],p
    else:
        assert sha(owned)==initial and sha(marker)==marker_before and sha(historical)==initial
    assert all(sha(p)==h for p,h in source.items())
    config=d/"config/rockdock";assert json.loads((config/"settings.json").read_text())["ai_help_opt_in"] is False
    profiles=config/"siwc/profiles.json";data=json.loads(profiles.read_text());assert data["registrations"]==[] and data["host"].startswith("urn:uuid:")
    assert profiles.stat().st_mode&0o777==0o600 and profiles.parent.stat().st_mode&0o777==0o700
    assert not any("token" in p.name for p in profiles.parent.iterdir())
    if preview:
        assert (d/"capture.png").is_file()
        shutil.copyfile(d/"capture.png",preview)
    print("Actual Qt SIWC consent, real loopback startup, cancel and opt-out; "+("modal cancel and single confirmed synthetic ITL playlist PASS" if review else "no browser launched, account/ITL/media unchanged PASS"))
