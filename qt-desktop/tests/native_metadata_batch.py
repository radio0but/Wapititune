#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Native batch Get Info, schema2 provenance and stable playlist view.
Run after compiled probe/CLI/Qt in isolated no-network/no-audio bubblewrap.
The fixture contains only original synthetic silence.
"""
import hashlib,json,os,pathlib,plistlib,sqlite3,subprocess,tempfile,shutil
from smoke import ROOT,BIN

def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
with tempfile.TemporaryDirectory(prefix="wapititune-native-batch-") as t:
    d=pathlib.Path(t);case=d/"fixture";cli=ROOT/"target/debug/rockdock"
    subprocess.run([str(ROOT/"target/debug/examples/itl_native_managed_probe"),str(case)],check=True,capture_output=True)
    management=case/"management";itl=management/"Wapititune Library.itl";marker=management/".Wapititune Library.itl.wapititune-edit-owner.json"
    expected=json.loads((case/"expected.json").read_text());orig=sha(itl);marksha=sha(marker);backups=len(list(management.glob(".wapititune-edit-backup-*.itl")))
    before={p:sha(p) for folder in (case/"fictional-originals",case/"Wapititune Media") for p in folder.rglob("*") if p.is_file()}
    ledger={p:sha(p) for p in management.glob("*.wapititune-copy-*.json")}
    repeated=next(x for x in expected["Playlists"] if x["Name"]=="Fictional managed PID repeats");ids={str(x["Track ID"]) for x in repeated["Playlist Items"]};assert len(ids)==2
    def run(mode,source):
        p=d/mode;p.mkdir();cfg=p/"config";cache=p/"cache";runtime=p/"runtime";cfg.mkdir();cache.mkdir();runtime.mkdir(mode=0o700)
        env=os.environ|{"HOME":str(p),"XDG_CONFIG_HOME":str(cfg),"XDG_CACHE_HOME":str(cache),"XDG_RUNTIME_DIR":str(runtime),"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion","ROCKDOCK_QT_CAPTURE_MODE":mode,"ROCKDOCK_QT_CAPTURE":str(p/"capture.png")}
        result=subprocess.run([str(BIN),str(source)],env=env,capture_output=True,text=True,timeout=65)
        print(result.stdout,result.stderr);assert result.returncode==0,result.returncode
        assert (p/"capture.png").stat().st_size>5000
        if mode=="native-batch-metadata":assert "WAPITITUNE_NATIVE_BATCH_CONTEXT_OK" in result.stderr
    run("native-batch-metadata",itl)
    db=d/"after.sqlite";subprocess.run([str(cli),"import-itl-experimental",str(itl),str(db)],check=True,capture_output=True)
    with sqlite3.connect(f"file:{db}?mode=ro",uri=True) as cx:after={str(i):json.loads(raw) for i,raw in cx.execute("SELECT track_id,raw FROM tracks")}
    assert set(after)==set(expected["Tracks"])
    for i,raw in after.items():
        row=expected["Tracks"][i].copy()
        if i in ids:
            row.pop("Artist",None)
            row.update(Genre="batchgenre",Comments="verified batch")
        assert raw==row
    xml=d/"after.xml";subprocess.run([str(cli),"export-xml",str(db),str(xml)],check=True,capture_output=True)
    actual=next(p for p in plistlib.loads(xml.read_bytes())["Playlists"] if p["Name"]==repeated["Name"])
    assert actual["Playlist Persistent ID"]==repeated["Playlist Persistent ID"] and actual["Playlist Items"]==repeated["Playlist Items"]
    assert json.loads(marker.read_text())["sha256"]==sha(itl)!=orig and json.loads(marker.read_text())["schema"]==2
    assert len(list(management.glob(".wapititune-edit-backup-*.itl")))==backups+1
    assert any(sha(p)==orig for p in management.glob(".wapititune-edit-backup-*.itl")) and any(sha(p)==marksha for p in management.glob(".wapititune-edit-marker-*.json"))
    assert all(sha(p)==h for p,h in (before|ledger).items())
    historical=d/"external.itl";shutil.copyfile(itl,historical);old=sha(historical)
    run("native-batch-metadata-readonly",historical);assert sha(historical)==old and not (d/".external.itl.wapititune-edit-owner.json").exists()
    print("Native batch Get Info: unique selection, mixed-field clear, cancel, exact fields, preserved playlist, original bytes, schema2 ledger and historical gate PASS")
