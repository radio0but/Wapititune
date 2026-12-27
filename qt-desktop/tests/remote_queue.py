#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Synthetic native ITL queue: two remote submissions, restart, local approvals."""
import hashlib,json,os,plistlib,subprocess,tempfile,time,sys
from pathlib import Path
from smoke import ROOT,BIN,fixture
CLI=ROOT/"target/debug/rockdock";HELPER=ROOT/"scripts/wapititune-assistant.py"
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def cmd(*args):return subprocess.run([str(CLI),*map(str,args)],check=True,capture_output=True,text=True)
def local(env,*args,payload=None,ok=True):
    r=subprocess.run(["python3",str(HELPER),*map(str,args)],env=env,input=json.dumps(payload) if payload is not None else None,capture_output=True,text=True,timeout=8)
    assert (r.returncode==0)==ok,(args,r.stderr)
    return json.loads(r.stdout) if ok else None
def until(f,seconds=12):
    end=time.monotonic()+seconds
    while time.monotonic()<end:
        v=f()
        if v:return v
        time.sleep(.05)
    raise RuntimeError("Queue test timed out")
with tempfile.TemporaryDirectory(prefix="wapititune-device-qt-smoke-") as td:
    d=Path(td).resolve();(d/"synthetic-fixture.marker").write_text("Wapititune synthetic silence test only\n")
    target=d/"ai-target";target.mkdir();source=d/"source";source.mkdir()
    for i,(n,title) in enumerate((("a.wav","A first"),("b.wav","B second"),("c.wav","C third")),1):fixture(source/n,title,"Synthetic","Silent album",2001,i)
    initial_media={p:sha(p) for p in source.iterdir()};owned=target/"owned.itl";cmd("create-itl-experimental",source,owned)
    historical=target/"historical.itl";historical.write_bytes(owned.read_bytes());baseline=sha(owned)
    marker=owned.with_name(".owned.itl.wapititune-edit-owner.json");marker_before=sha(marker)
    for n in ("runtime","cache","config"):(d/n).mkdir(mode=0o700)
    env=os.environ|{"HOME":str(d),"XDG_CONFIG_HOME":str(d/"config"),"XDG_CACHE_HOME":str(d/"cache"),"XDG_RUNTIME_DIR":str(d/"runtime"),"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion","ROCKDOCK_QT_CAPTURE_MODE":"remote-assistant","ROCKDOCK_QT_CAPTURE":str(d/"capture.png"),"ROCKDOCK_QT_TEST_APPEND":str(target),"WAPITITUNE_MPRIS":"0"}
    queue=d/"config/rockdock/pending-playlists/queue.json";live="--live" in sys.argv
    log=d/"qt.log"
    with log.open("w") as f:proc=subprocess.Popen([str(BIN),str(owned)],env=env|{"ROCKDOCK_QT_FOLDER_CHOICE":json.dumps({"remote":"queue-live" if live else "queue"})},stdout=f,stderr=f)
    try:
        until(lambda:"REMOTE_LEASE_READY" in log.read_text());lease=local(env,"remote-list")["sessions"][0]
        def deposit(name,order):
            begin=local(env,"remote-begin",lease,payload={"prompt":"Fictitious "+name,"confirmed":True})
            assert begin["deferred"] and begin["status"]=="search"
            found=local(env,"search",lease,payload={"field":"artist","match":"exact","value":"Synthetic","limit":100});ids={r["title"]:r["id"] for r in found["tracks"]}
            proposal={"session":begin["session"],"name":name,"tracks":[ids[t] for t in order]}
            assert local(env,"propose",lease,payload=proposal)["status"]=="pending_remote_review"
            return begin["session"]
        a=deposit("Queue first",["C third","A first","C third"])
        status=until(lambda:(r if (r:=local(env,"remote-status",lease))["status"]=="queued" else None))
        assert status["receipt"]["name"]=="Queue first" and not status["nonce"]
        local(env,"remote-confirm",lease,payload={"session":a,"review_hash":"0"*64,"nonce":"0"*48,"confirmed":True},ok=False)
        assert sha(owned)==baseline and sha(marker)==marker_before
        b=deposit("Queue second",["B second","A first"]);assert a!=b
        assert proc.wait(timeout=16)==0,log.read_text();assert "REMOTE_QUEUE_STAGED" in log.read_text()
        if live:
            assert "REMOTE_QUEUE_LIVE_APPROVED" in log.read_text()
            assert json.loads(queue.read_text())["drafts"]==[]
        else:
            assert sha(owned)==baseline and sha(marker)==marker_before
            rows=json.loads(queue.read_text())["drafts"];assert [r["name"] for r in rows]==["Queue first","Queue second"] and all(r["status"]=="pending" for r in rows)
        assert local(env,"remote-list")=={"sessions":[]}
        assert queue.stat().st_mode&0o777==0o600
    finally:
        if proc.poll() is None:proc.terminate();proc.wait(timeout=5)
    if not live:
        resumed=subprocess.run([str(BIN),str(owned)],env=env|{"ROCKDOCK_QT_FOLDER_CHOICE":json.dumps({"remote":"queue-resume"})},capture_output=True,text=True,timeout=45)
        assert resumed.returncode==0 and "REMOTE_QUEUE_APPROVED" in resumed.stderr,(resumed.returncode,resumed.stderr)
    assert json.loads(queue.read_text())["drafts"]==[] and sha(owned)!=baseline
    assert local(env,"remote-list")=={"sessions":[]}
    after=d/"after.sqlite";xml=d/"after.xml";cmd("import-itl-experimental",owned,after);cmd("export-xml",after,xml)
    data=plistlib.loads(xml.read_bytes());ids={v["Name"]:v["Track ID"] for v in data["Tracks"].values()};lists={p["Name"]:p for p in data["Playlists"]}
    assert [m["Track ID"] for m in lists["Queue first"]["Playlist Items"]]==[ids["C third"],ids["A first"],ids["C third"]]
    assert [m["Track ID"] for m in lists["Queue second"]["Playlist Items"]]==[ids["B second"],ids["A first"]]
    assert sha(historical)==baseline and all(sha(p)==v for p,v in initial_media.items())
    print("Two deferred proposals, no ITL writes before local approval, "+("hook stays active" if live else "restart persistence")+", two exact ordered playlists, original media unchanged PASS")
