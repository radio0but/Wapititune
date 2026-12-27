#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual Qt/CLI catalogue permission, 40k fictional metadata + native silence lab."""
import hashlib,json,os,plistlib,sqlite3,subprocess,sys,tempfile,time
from pathlib import Path
from smoke import ROOT,BIN,fixture
CLI=ROOT/"target/debug/rockdock";BRIDGE=ROOT/"scripts/wapititune-assistant.py"
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def cmd(*a):return subprocess.run([str(CLI),*map(str,a)],check=True,capture_output=True,text=True)
def local(env,*a,input=None,ok=True):
    p=subprocess.run([sys.executable,str(BRIDGE),*map(str,a)],env=env,input=input,text=True,capture_output=True,timeout=5)
    assert (p.returncode==0)==ok,(a,p.stderr)
    return json.loads(p.stdout) if ok else None
def wait(log,proc,marker,timeout=22):
    end=time.monotonic()+timeout
    while time.monotonic()<end:
        if marker in log.read_text(errors="replace"):return
        if proc.poll() is not None:raise AssertionError(log.read_text(errors="replace"))
        time.sleep(.025)
    raise AssertionError(marker+" missing "+log.read_text(errors="replace"))
def fingerprint(db):
    h=hashlib.sha256()
    with sqlite3.connect(f"file:{db}?mode=ro",uri=True) as c:
        for row in c.execute("SELECT track_id,raw FROM tracks ORDER BY track_id"):h.update(repr(row).encode())
    return h.hexdigest()
def run(d,source,large):
    target=d/"ai-target"
    (d/"cache").mkdir(mode=0o700,exist_ok=True)
    with tempfile.TemporaryDirectory(prefix="wp-ai-catalog-run-") as runtime:
        env=os.environ|{"HOME":str(d),"XDG_CONFIG_HOME":str(d/"config"),"XDG_CACHE_HOME":str(d/"cache"),"XDG_RUNTIME_DIR":runtime,
            "QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion",
            "ROCKDOCK_QT_CAPTURE_MODE":"ai-catalog-bridge","ROCKDOCK_QT_CAPTURE":str(d/"capture.png"),"ROCKDOCK_QT_TEST_APPEND":str(target)}
        assert local(env,"list")=={"sessions":[]}
        initial=sha(source)
        log=d/"qt.log";log.write_text("")
        with log.open("wb") as f:
            proc=subprocess.Popen([str(BIN),str(source)],env=env,stdout=f,stderr=f)
            try:
                wait(log,proc,"CATALOG_BRIDGE_READY")
                session=Path(local(env,"list")["sessions"][0])
                prompt=local(env,"prompt",session);assert prompt["text"]=="Find three diagnostic catalogue songs" and prompt["scope"]=="catalog"
                local(env,"metadata",session,ok=False)
                query={"field":"artist","match":"exact","value":"ÉTOILE FICTION","limit":100}
                st=time.monotonic()
                a=local(env,"search",session,input=json.dumps(query))
                print("Exact artist query round trip",round((time.monotonic()-st)*1000,2),"ms")
                assert a["session"]==prompt["session"]
                assert len(a["tracks"])==(100 if large else 2) and all(r["artist"]=="Étoile Fiction" for r in a["tracks"])
                assert all(set(r)=={"id","title","artist","album","genre","duration_ms","persistent_id","year","rating","play_count"} for r in a["tracks"])
                assert "Location" not in json.dumps(a) and "private" not in json.dumps(a) and "file:" not in json.dumps(a)
                if large:
                    cursor=a["next_cursor"];assert cursor
                    b=local(env,"search",session,input=json.dumps(query|{"cursor":cursor}))
                    assert len(b["tracks"])==20 and b["next_cursor"] is None
                    local(env,"search",session,input=json.dumps(query|{"cursor":cursor}),ok=False)
                else:assert a["next_cursor"] is None
                other=local(env,"search",session,input=json.dumps({"field":"artist","match":"contains","value":"Boogie","limit":100}))
                assert len(other["tracks"])==(5 if large else 1)
                first=a["tracks"][0];second=other["tracks"][0]
                overlap=local(env,"search",session,input=json.dumps({"field":"title","match":"exact","value":first["title"],"limit":1}))
                assert overlap["tracks"][0]["id"]==first["id"]
                local(env,"search",session,input=json.dumps(query|{"field":"artist; DROP TABLE"}),ok=False)
                assert local(env,"search",session,input=json.dumps(query|{"value":"' OR 1=1 --"}))["tracks"]==[]
                local(env,"search",session,input=json.dumps(query|{"limit":101}),ok=False)
                proposal={"session":a["session"],"name":"Synthetic catalogue assistant","tracks":[first["id"],second["id"],first["id"]]}
                local(env,"propose",session,input=json.dumps(proposal|{"tracks":["c_fabricated"]}),ok=False)
                assert sha(source)==initial
                assert local(env,"propose",session,input=json.dumps(proposal))["status"]=="pending_gui_confirmation"
                local(env,"propose",session,input=json.dumps(proposal),ok=False)
                wait(log,proc,"CATALOG_BRIDGE_REVIEW_PENDING")
                wait(log,proc,"CATALOG_BRIDGE_GUI_CONFIRMED")
                assert proc.wait(timeout=15)==0
                assert not session.exists() and local(env,"list")=={"sessions":[]}
            finally:
                if proc.poll() is None:
                    proc.terminate()
                    try:proc.wait(timeout=3)
                    except subprocess.TimeoutExpired:proc.kill();proc.wait()
        print(log.read_text(errors="replace"))
        return [first["title"],second["title"],first["title"]]
def validate(db,d,names):
    after=d/"after.xml";cmd("export-xml",db,after);p=plistlib.loads(after.read_bytes())
    rows={v["Track ID"]:v["Name"] for v in p["Tracks"].values()}
    result=[x for x in p["Playlists"] if x["Name"]=="Synthetic catalogue assistant"]
    assert len(result)==1
    assert [rows[v["Track ID"]] for v in result[0]["Playlist Items"]]==names
    return p
for large in (True,False):
    with tempfile.TemporaryDirectory(prefix="wapititune-device-qt-smoke-") as td:
        d=Path(td).resolve();(d/"synthetic-fixture.marker").write_text("Wapititune synthetic silence test only\n");target=d/"ai-target";target.mkdir()
        if large:
            tracks={str(i):{"Track ID":i,"Persistent ID":f"{i:016X}","Name":f"Synthetic catalogue item {i:05}","Artist":"Étoile Fiction" if i<=120 else "Boogie Fiction" if i<=125 else f"Fictional artist {i%1000}","Album":"Fictional album","Genre":"Rock","Total Time":1000,"Location":f"file:///private/fictional-{i}.mp3","Comments":"private sentinel"} for i in range(1,40001)}
            xml=d/"library.xml";xml.write_bytes(plistlib.dumps({"Library Persistent ID":"1234567890123456","Tracks":tracks,"Playlists":[]}));del tracks
            db=d/"catalog.sqlite";cmd("cache-build",xml,db);digest=sha(xml);meta=fingerprint(db)
            names=run(d,db,True);validate(db,d,names)
            assert sha(xml)==digest and fingerprint(db)==meta
        else:
            music=d/"source";music.mkdir()
            for i,(file,title,artist) in enumerate((("a.wav","A first","Étoile Fiction"),("b.wav","B second","Boogie Fiction"),("c.wav","C third","Étoile Fiction")),1):
                fixture(music/file,title,artist,"Silent album",2001,i)
            old={p:sha(p) for p in music.iterdir()}
            owned=target/"owned.itl";cmd("create-itl-experimental",music,owned);initial=sha(owned)
            before=d/"before.sqlite";cmd("import-itl-experimental",owned,before);first=d/"before.xml";cmd("export-xml",before,first)
            initial_projection=plistlib.loads(first.read_bytes())
            names=run(d,owned,False);db=d/"after.sqlite";cmd("import-itl-experimental",owned,db);p=validate(db,d,names)
            assert p["Tracks"]==initial_projection["Tracks"] and all(sha(f)==h for f,h in old.items())
            assert any(sha(f)==initial for f in target.glob(".wapititune-edit-backup-*.itl"))
            assert json.loads(owned.with_name(".owned.itl.wapititune-edit-owner.json").read_text())["sha256"]==sha(owned)!=initial
print("Actual Qt/CLI catalogue scope: 40k exact/multi-query/cursor/stable alias, no automatic export, strict refusal, GUI-only commit; native repeat and source/backup PASS")
