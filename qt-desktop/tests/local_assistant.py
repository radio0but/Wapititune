#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual isolated Qt GUI + independent local CLI process, synthetic silent data."""
import hashlib
import json
import os
from pathlib import Path
import plistlib
import socket
import subprocess
import sys
import tempfile
import time

from smoke import ROOT, BIN, fixture
CLI = ROOT / "target/debug/rockdock"
BRIDGE = ROOT / "scripts/wapititune-assistant.py"

def sha(p): return hashlib.sha256(p.read_bytes()).hexdigest()
def cmd(*args): return subprocess.run([str(CLI), *map(str,args)], check=True, capture_output=True, text=True)

def wait_for(log, proc, marker, timeout=12):
    end = time.monotonic()+timeout
    while time.monotonic()<end:
        if marker in log.read_text(errors="replace"): return
        if proc.poll() is not None: raise AssertionError(log.read_text(errors="replace"))
        time.sleep(.025)
    raise AssertionError("marker missing: "+marker+"\n"+log.read_text(errors="replace"))

def local(env,*args,input=None,ok=True):
    result=subprocess.run([sys.executable,str(BRIDGE),*map(str,args)],env=env,input=input,text=True,capture_output=True,timeout=4)
    assert (result.returncode==0)==ok,(args,result.stderr)
    return json.loads(result.stdout) if ok else None

with tempfile.TemporaryDirectory(prefix="wapititune-device-qt-smoke-") as td:
    d=Path(td).resolve();(d/"synthetic-fixture.marker").write_text("Wapititune synthetic silence test only\n")
    target=d/"ai-target";target.mkdir();music=d/"source";music.mkdir()
    for i,(name,title) in enumerate((("a.wav","A first"),("b.wav","B second"),("c.wav","C third")),1):
        fixture(music/name,title,"Synthetic","Silent album",2001,i)
    source={p:sha(p) for p in music.iterdir()}
    owned=target/"owned.itl";cmd("create-itl-experimental",music,owned)
    before=d/"before.sqlite";cmd("import-itl-experimental",owned,before)
    firstxml=d/"before.xml";cmd("export-xml",before,firstxml);first=plistlib.loads(firstxml.read_bytes())
    ids={v["Name"]:v["Track ID"] for v in first["Tracks"].values()}
    other=d/"other.sqlite";other.write_bytes(before.read_bytes());other_sha=sha(other)
    initial=sha(owned);marker=owned.with_name(".owned.itl.wapititune-edit-owner.json");marker_before=sha(marker)
    # Keep AF_UNIX address shorter than Linux sun_path length.
    with tempfile.TemporaryDirectory(prefix="wp-ai-run-") as runtime:
        runtime=Path(runtime);runtime.chmod(0o700);(d/"cache").mkdir(mode=0o700)
        env=os.environ|{"HOME":str(d),"XDG_CONFIG_HOME":str(d/"config"),"XDG_CACHE_HOME":str(d/"cache"),"XDG_RUNTIME_DIR":str(runtime),
            "QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion",
            "ROCKDOCK_QT_CAPTURE_MODE":"ai-help-bridge","ROCKDOCK_QT_CAPTURE":str(d/"capture.png"),"ROCKDOCK_QT_TEST_APPEND":str(target)}
        assert local(env,"list")=={"sessions":[]}
        log=d/"qt.log";log.touch()
        with log.open("wb") as f:
            proc=subprocess.Popen([str(BIN),str(owned)],env=env,stdout=f,stderr=f)
            try:
                seen=[]
                for i in (1,2,3):
                    wait_for(log,proc,f"LOCAL_BRIDGE_READY_{i}")
                    session=Path(local(env,"list")["sessions"][0]);seen.append(session)
                    assert len(set(seen))==i and session.stat().st_mode&0o777==0o700
                    assert (session/"capability").stat().st_mode&0o777==0o600 and (session/"bridge.sock").stat().st_mode&0o777==0o600
                    # Independent process with no authorized token: no metadata.
                    reject=subprocess.run([sys.executable,"-c",
                        "import socket,sys,json;s=socket.socket(socket.AF_UNIX);s.connect(sys.argv[1]);s.sendall(b'{\"operation\":\"metadata\",\"token\":\"wrong\"}\\n');r=json.loads(s.makefile('rb').readline());assert 'error' in r and 'metadata' not in r",
                        str(session/"bridge.sock")],env=env,check=True,capture_output=True,timeout=4)
                    prompt=local(env,"prompt",session);assert prompt["text"]=="Prepare the fictional C A C playlist" and prompt["scope"]=="selection"
                    export=local(env,"metadata",session);assert export["session"]==prompt["session"]
                    assert export["version"]==1 and len(export["tracks"])==3
                    assert all(set(row)=={"id","title","artist","album","genre","duration_ms"} for row in export["tracks"])
                    assert "file:" not in json.dumps(export) and str(d) not in json.dumps(export)
                    assert (session/"capability").read_text() not in json.dumps(export)
                    prop={"session":export["session"],"name":"Synthetic local assistant","tracks":["t3","t1","t3"]}
                    local(env,"propose",session,input=json.dumps(prop|{"tracks":["t999"]}),ok=False)
                    local(env,"propose",session,input=json.dumps(prop|{"delete":True}),ok=False)
                    # No app write even after invalid requests; only the last
                    # phase permits actual confirmation in the GUI.
                    assert sha(owned)==initial and sha(marker)==marker_before
                    assert local(env,"propose",session,input=json.dumps(prop))["status"]=="pending_gui_confirmation"
                    local(env,"propose",session,input=json.dumps(prop),ok=False)
                    if i==1:
                        wait_for(log,proc,"LOCAL_BRIDGE_REVOKED_1")
                        assert not session.exists() and sha(owned)==initial
                        local(env,"metadata",session,ok=False);local(env,"prompt",session,ok=False)
                    if i==2:
                        wait_for(log,proc,"LOCAL_BRIDGE_SWITCH_REVOKED")
                        assert not session.exists() and sha(owned)==initial
                        local(env,"metadata",session,ok=False)
                wait_for(log,proc,"LOCAL_BRIDGE_GUI_CONFIRMED")
                assert proc.wait(timeout=10)==0,log.read_text(errors="replace")
                assert local(env,"list")=={"sessions":[]}
                assert json.loads((d/"config/rockdock/settings.json").read_text())["ai_help_opt_in"] is True
                assert all(not s.exists() for s in seen)
            finally:
                if proc.poll() is None:
                    proc.terminate()
                    try: proc.wait(timeout=3)
                    except subprocess.TimeoutExpired: proc.kill();proc.wait()
        print(log.read_text(errors="replace"))
    finaldb=d/"after.sqlite";cmd("import-itl-experimental",owned,finaldb)
    finalxml=d/"after.xml";cmd("export-xml",finaldb,finalxml);final=plistlib.loads(finalxml.read_bytes())
    assert first["Tracks"]==final["Tracks"] and sha(other)==other_sha
    matches=[p for p in final["Playlists"] if p["Name"]=="Synthetic local assistant"]
    assert len(matches)==1
    assert [m["Track ID"] for m in matches[0]["Playlist Items"]]==[ids["C third"],ids["A first"],ids["C third"]]
    assert all(sha(p)==h for p,h in source.items())
    assert any(sha(p)==initial for p in target.glob(".wapititune-edit-backup-*.itl"))
    assert json.loads(marker.read_text())["sha256"]==sha(owned)!=initial
    print("Local assistant actual Qt + independent CLI: opt-in, wrong token/IDs/actions, replay, revoke, library change, pending-only, GUI-confirmed C-A-C, exact source/other catalog/backup PASS")
