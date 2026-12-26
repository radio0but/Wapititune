#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual Qt one-step native ITL undo; synthetic fixtures only, no hardware."""
import hashlib,json,os,sqlite3,subprocess,tempfile
from pathlib import Path
from smoke import ROOT,BIN,fixture
CLI=ROOT/"target/debug/rockdock"
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def edit(lib,operation):
    path=lib.parent/"operation.json";path.write_text(json.dumps(operation))
    result=subprocess.run([str(CLI),"itl-edit-copy",str(lib),digest(lib),str(path)],check=True,capture_output=True,text=True)
    path.unlink()
    result=json.loads(result.stdout)
    assert result.get("undo_available") is True,result
    return result
def marker_path(lib):return lib.with_name("."+lib.name+".wapititune-edit-owner.json")
def setup(d,schema):
    if schema==2:
        case=d/"fixture"
        subprocess.run([str(ROOT/"target/debug/examples/itl_native_managed_probe"),str(case)],check=True,capture_output=True)
        lib=case/"management/Wapititune Library.itl"
        expected=json.loads((case/"expected.json").read_text())
        playlist="Fictional managed PID repeats"
        selected=next(x for x in expected["Playlists"] if x["Name"]==playlist)
        order=[x["Track ID"] for x in selected["Playlist Items"]];pid=selected["Playlist Persistent ID"]
        paths=[p for folder in (case/"fictional-originals",case/"Wapititune Media") for p in folder.rglob("*") if p.is_file()]
        paths+=list(lib.parent.glob("*.wapititune-copy-*.json"))
    else:
        source=d/"source";source.mkdir();folder=d/"library";folder.mkdir()
        fixture(source/"a.wav","Fictional A","Synthetic","Album",2000,1)
        fixture(source/"b.wav","Fictional B","Synthetic","Album",2000,2)
        lib=folder/"Wapititune Library.itl"
        subprocess.run([str(CLI),"create-itl-experimental",str(source),str(lib)],check=True,capture_output=True)
        db=d/"fixture.sqlite";subprocess.run([str(CLI),"import-itl-experimental",str(lib),str(db)],check=True,capture_output=True)
        with sqlite3.connect(f"file:{db}?mode=ro",uri=True) as cx:ids=[int(row[0]) for row in cx.execute("SELECT track_id FROM tracks ORDER BY track_id")]
        order=[ids[0],ids[1],ids[0]];playlist="Fictional repeated"
        pid=edit(lib,dict(op="create_playlist",name=playlist,members=order))["playlist_pid"]
        paths=list(source.iterdir())
    assert len(order)==3 and order[0]==order[2]!=order[1]
    marker=marker_path(lib);assert json.loads(marker.read_text())["schema"]==schema
    return lib,marker,playlist,pid,order,{p:digest(p) for p in paths}
def run(d,lib,scenario,label):
    profile=d/label;profile.mkdir();runtime=profile/"runtime";runtime.mkdir(mode=0o700)
    cap=profile/"capture.png"
    env=os.environ|{"HOME":str(profile),"XDG_CONFIG_HOME":str(profile/"config"),"XDG_CACHE_HOME":str(profile/"cache"),"XDG_RUNTIME_DIR":str(runtime),"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion","ROCKDOCK_QT_CAPTURE":str(cap),"ROCKDOCK_QT_CAPTURE_MODE":"native-itl-undo","ROCKDOCK_QT_FOLDER_CHOICE":json.dumps(scenario)}
    result=subprocess.run([str(BIN),str(lib)],env=env,capture_output=True,text=True,timeout=80)
    print(result.stdout,result.stderr);assert result.returncode==0,(label,result.returncode)
    assert cap.stat().st_size>5000
def snapshot(lib):return {p:digest(p) for p in lib.parent.iterdir() if p.is_file()}
with tempfile.TemporaryDirectory(prefix="wapititune-native-undo-ui-") as tmp:
    root=Path(tmp)
    for schema in (1,2):
        d=root/f"schema-{schema}";d.mkdir();lib,marker,playlist,pid,order,media=setup(d,schema)
        previous=digest(lib);previous_marker=digest(marker)
        operation=dict(op="replace_playlist_members",pid=pid,expected=order,members=order[:2]) if schema==1 else dict(op="track_metadata",ids=[order[0]],patch={"Comments":"Synthetic undo experiment"})
        report=edit(lib,operation)
        current=digest(lib);current_marker=digest(marker)
        assert current!=previous and current_marker!=previous_marker and report["sha256"]==current
        prev_backup=Path(report["backup"]);prev_marker_backup=Path(report["previous_marker_backup"])
        assert digest(prev_backup)==previous and digest(prev_marker_backup)==previous_marker
        stable=snapshot(lib);scenario=dict(current=current,previous=previous,edit="playlist-members" if schema==1 else "track-metadata",playlist=playlist)
        for action in ("cancel","stale"):
            run(d,lib,scenario|{"action":action},action);assert snapshot(lib)==stable
        run(d,lib,scenario|{"action":"apply"},"apply")
        assert digest(lib)==previous and digest(marker)==previous_marker
        assert digest(prev_backup)==previous and digest(prev_marker_backup)==previous_marker
        # Exact replaced current revision and marker survive the restore.
        assert any(digest(p)==current for p in lib.parent.glob(".*.itl"))
        assert any(digest(p)==current_marker for p in lib.parent.glob(".*.json") if p!=marker)
        assert all(digest(p)==h for p,h in media.items())
        restored=snapshot(lib);run(d,lib,{"action":"blocked"},"second-undo");assert snapshot(lib)==restored
        historical=d/"historical.itl";historical.write_bytes(lib.read_bytes());old=digest(historical)
        run(d,historical,{"action":"blocked"},"historical");assert digest(historical)==old and not marker_path(historical).exists()
        if schema==1:
            op=d/"unsupported.json";op.write_text(json.dumps(dict(op="create_playlist_folder",name="Unsupported undo folder",parent=None)))
            subprocess.run([str(CLI),"itl-edit-copy",str(lib),digest(lib),str(op)],check=True,capture_output=True)
            unchanged=snapshot(lib);run(d,lib,{"action":"blocked"},"unsupported-folder");assert snapshot(lib)==unchanged
        # Fresh ordinary edit remains eligible after the completed undo, but
        # tampered backup must never restore (even if active ITL itself reads).
        r=edit(lib,dict(op="track_metadata",ids=[order[0]],patch={"Comments":"Tampered backup experiment"}))
        damaged=Path(r["backup"]);damaged.write_bytes(damaged.read_bytes()+b"foreign synthetic")
        blocked=snapshot(lib);run(d,lib,{"action":"blocked"},"tampered-backup");assert snapshot(lib)==blocked
        assert all(digest(p)==h for p,h in media.items())
    print("Qt native undo schema1/2: exact duplicate playlist context, cancel/stale/blocked, verified restore and recovery bytes, immutable ledger and source files.")
