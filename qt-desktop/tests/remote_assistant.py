#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual synthetic same-UID remote consent, two sequential native playlists."""
import hashlib,json,os,plistlib,subprocess,tempfile,time
from pathlib import Path
from smoke import ROOT,BIN,fixture
CLI=ROOT/"target/debug/rockdock";HELPER=ROOT/"scripts/wapititune-assistant.py"
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def cmd(*args):return subprocess.run([str(CLI),*map(str,args)],check=True,capture_output=True,text=True)
def local(env,*args,payload=None,ok=True):
    result=subprocess.run(["python3",str(HELPER),*map(str,args)],env=env,input=json.dumps(payload) if payload is not None else None,capture_output=True,text=True,timeout=8)
    assert (result.returncode==0)==ok,(args,result.stderr)
    return json.loads(result.stdout) if ok else None
def until(f,seconds=10):
    end=time.monotonic()+seconds
    while time.monotonic()<end:
        v=f()
        if v:return v
        time.sleep(0.06)
    raise RuntimeError("Remote test timed out")
with tempfile.TemporaryDirectory(prefix="wapititune-device-qt-smoke-") as td:
    d=Path(td).resolve();(d/"synthetic-fixture.marker").write_text("Wapititune synthetic silence test only\n")
    target=d/"ai-target";target.mkdir();source=d/"source";source.mkdir()
    for i,(name,title) in enumerate((("a.wav","A first"),("b.wav","B second"),("c.wav","C third")),1):fixture(source/name,title,"Synthetic","Silent album",2001,i)
    original={p:sha(p) for p in source.iterdir()};owned=target/"owned.itl";cmd("create-itl-experimental",source,owned);historical=target/"historical.itl";historical.write_bytes(owned.read_bytes());initial=sha(owned)
    marker=owned.with_name(".owned.itl.wapititune-edit-owner.json");marker_before=sha(marker)
    for n in ("runtime","cache","config"):(d/n).mkdir(mode=0o700)
    env=os.environ|{"HOME":str(d),"XDG_CONFIG_HOME":str(d/"config"),"XDG_CACHE_HOME":str(d/"cache"),"XDG_RUNTIME_DIR":str(d/"runtime"),"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion","ROCKDOCK_QT_CAPTURE_MODE":"remote-assistant","ROCKDOCK_QT_CAPTURE":str(d/"capture.png"),"ROCKDOCK_QT_TEST_APPEND":str(target)}
    proc=subprocess.run([str(BIN),str(historical)],env=env,capture_output=True,text=True,timeout=30);assert proc.returncode==0 and "REMOTE_HISTORICAL_DENIED" in proc.stderr,(proc.returncode,proc.stderr)
    assert local(env,"remote-list")=={"sessions":[]} and sha(historical)==initial
    (d/"config").rename(d/"historical-config");(d/"config").mkdir(mode=0o700);log=d/"qt.log"
    with log.open("w") as f:proc=subprocess.Popen([str(BIN),str(owned)],env=env,stdout=f,stderr=f)
    try:
        until(lambda:"REMOTE_LEASE_READY" in log.read_text(),12)
        sessions=local(env,"remote-list")["sessions"];assert len(sessions)==1;lease=sessions[0];assert local(env,"list")=={"sessions":[]}
        # No query or creation without a new explicitly authorized request.
        local(env,"search",lease,payload={"field":"artist","match":"exact","value":"Synthetic","limit":100},ok=False)
        local(env,"remote-begin",lease,payload={"prompt":"fictional prompt","confirmed":False},ok=False)
        def review(title,order):
            begin=local(env,"remote-begin",lease,payload={"prompt":"Find synthetic music for "+title,"confirmed":True});session=begin["session"];assert begin["status"]=="search"
            local(env,"search",lease,payload={"field":"title","match":"contains","value":"","limit":100},ok=False)
            found=local(env,"search",lease,payload={"field":"artist","match":"exact","value":"Synthetic","limit":100});assert len(found["tracks"])==3 and found["session"]==session
            ids={r["title"]:r["id"] for r in found["tracks"]};proposal={"session":session,"name":title,"tracks":[ids[t] for t in order]}
            assert local(env,"propose",lease,payload=proposal)["status"]=="pending_remote_review";local(env,"propose",lease,payload=proposal,ok=False)
            status=until(lambda:(r if (r:=local(env,"remote-status",lease))["status"]=="reviewed" else None));assert status["review"]["name"]==title and [r["title"] for r in status["review"]["tracks"]]==order
            return {"session":session,"review_hash":status["review_hash"],"nonce":status["nonce"],"confirmed":True}
        one=review("Remote fictional first",["C third","A first","C third"]);assert sha(owned)==initial and sha(marker)==marker_before
        local(env,"remote-confirm",lease,payload=one|{"confirmed":False},ok=False);local(env,"remote-confirm",lease,payload=one|{"nonce":"0"*48},ok=False);local(env,"remote-confirm",lease,payload=one|{"review_hash":"0"*64},ok=False)
        assert sha(owned)==initial;assert local(env,"remote-confirm",lease,payload=one)["status"]=="pending_commit";local(env,"remote-confirm",lease,payload=one,ok=False)
        first=until(lambda:(r if (r:=local(env,"remote-status",lease))["status"]=="created" else None),20);assert first["receipt"]["name"]=="Remote fictional first" and first["receipt"]["track_count"]==3
        first_sha=sha(owned);assert first_sha!=initial and json.loads(marker.read_text())["sha256"]==first_sha
        # A later prompt in the same local lease requires its own review and distinct nonce/hash.
        cancelled=review("Never saved",["A first"]);assert cancelled["session"]!=one["session"] and cancelled["nonce"]!=one["nonce"]
        local(env,"remote-confirm",lease,payload=one,ok=False);assert local(env,"remote-cancel",lease,payload={"session":cancelled["session"]})["status"]=="cancelled";local(env,"remote-confirm",lease,payload=cancelled,ok=False);assert sha(owned)==first_sha
        two=review("Remote fictional second",["B second","A first","B second"]);assert two["session"] not in (one["session"],cancelled["session"])
        assert local(env,"remote-confirm",lease,payload=two)["status"]=="pending_commit";local(env,"remote-confirm",lease,payload=two,ok=False)
        second=until(lambda:(r if (r:=local(env,"remote-status",lease))["status"]=="created" else None),20);assert second["receipt"]["name"]=="Remote fictional second" and second["receipt"]["track_count"]==3 and second["receipt"]["playlist_pid"]!=first["receipt"]["playlist_pid"]
        assert proc.wait(timeout=15)==0,log.read_text();assert "REMOTE_TWO_PROMPTS_CREATED" in log.read_text();assert local(env,"remote-list")=={"sessions":[]}
    finally:
        if proc.poll() is None:proc.terminate();proc.wait(timeout=5)
    # Restart: persisted general Aide IA does not reactivate the remote lease. Each
    # scenario re-enables it explicitly on the synthetic window only.
    after_two=owned.read_bytes();after_two_sha=sha(owned);after_two_marker=marker.read_bytes();backup_before={p.name:sha(p) for p in target.glob(".wapititune-edit-backup-*.itl")}
    other=d/"other.sqlite";cmd("import-itl-experimental",historical,other);other_sha=sha(other)
    for scenario,signal in (("switch","REMOTE_SWITCH_REVOKED"),("close","REMOTE_CLOSE_REVOKED")):
        e=env|{"ROCKDOCK_QT_FOLDER_CHOICE":json.dumps({"remote":scenario})};r=subprocess.run([str(BIN),str(owned)],env=e,capture_output=True,text=True,timeout=30)
        assert r.returncode==0 and signal in r.stderr,(scenario,r.returncode,r.stderr);assert local(env,"remote-list")=={"sessions":[]}
    assert sha(other)==other_sha and sha(owned)==after_two_sha
    # Revocation at reviewed state leaves bytes unchanged (no phone confirmation).
    for scenario,signal in (("revoke","REMOTE_REVIEW_REVOKED"),("stale","REMOTE_STALE_REFUSED")):
        log=d/f"{scenario}.log";e=env|{"ROCKDOCK_QT_FOLDER_CHOICE":json.dumps({"remote":scenario})}
        with log.open("w") as f:proc=subprocess.Popen([str(BIN),str(owned)],env=e,stdout=f,stderr=f)
        try:
            until(lambda:"REMOTE_LEASE_READY" in log.read_text(),12);lease=local(env,"remote-list")["sessions"][0]
            if scenario=="revoke":
                begin=local(env,"remote-begin",lease,payload={"prompt":"Fictional revoke test","confirmed":True});found=local(env,"search",lease,payload={"field":"artist","match":"exact","value":"Synthetic","limit":100});local(env,"propose",lease,payload={"session":begin["session"],"name":"Never revoked","tracks":[found["tracks"][0]["id"]]})
                assert proc.wait(timeout=15)==0,log.read_text();assert signal in log.read_text();assert local(env,"remote-list")=={"sessions":[]};assert sha(owned)==after_two_sha
            else:
                stale=review("Never stale",["A first"])
                changed=after_two+b"synthetic-external-change";owned.write_bytes(changed)
                assert local(env,"remote-confirm",lease,payload=stale)["status"]=="pending_commit"
                status=until(lambda:(r if (r:=local(env,"remote-status",lease))["status"]=="verification_required" else None),12);assert status["receipt"] is None
                assert proc.wait(timeout=15)==0,log.read_text();assert signal in log.read_text();assert owned.read_bytes()==changed and marker.read_bytes()==after_two_marker
                owned.write_bytes(after_two) # restore the disposable synthetic fixture after app closed
        finally:
            if proc.poll() is None:proc.terminate();proc.wait(timeout=5)
        assert local(env,"remote-list")=={"sessions":[]} and {p.name:sha(p) for p in target.glob(".wapititune-edit-backup-*.itl")}==backup_before
    assert sha(owned)==after_two_sha and marker.read_bytes()==after_two_marker
    after=d/"after.sqlite";xml=d/"after.xml";cmd("import-itl-experimental",owned,after);cmd("export-xml",after,xml);data=plistlib.loads(xml.read_bytes());ids={v["Name"]:v["Track ID"] for v in data["Tracks"].values()}
    lists={p["Name"]:p for p in data["Playlists"]};assert not any(x in lists for x in ("Never saved","Never revoked","Never stale"))
    assert [m["Track ID"] for m in lists["Remote fictional first"]["Playlist Items"]]==[ids["C third"],ids["A first"],ids["C third"]]
    assert [m["Track ID"] for m in lists["Remote fictional second"]["Playlist Items"]]==[ids["B second"],ids["A first"],ids["B second"]]
    assert sha(historical)==initial and all(sha(p)==v for p,v in original.items())
    assert json.loads(marker.read_text())["sha256"]==sha(owned) and sha(owned)!=first_sha
    backups={sha(p) for p in target.glob(".wapititune-edit-backup-*.itl")};assert {initial,first_sha}.issubset(backups)
    print("Remote local lease: two separately confirmed native playlists, one cancelled, nonce/hash/replay/historical/disabled/restart/switch/close/revoke/stale gates; exact sources and backups PASS")
