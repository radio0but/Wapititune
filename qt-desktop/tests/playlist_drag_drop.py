#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Native Qt pointer events, ordered repeated occurrences, copied metadata only."""
import hashlib,json,os,plistlib,subprocess,tempfile,shutil
from pathlib import Path
from smoke import ROOT,BIN
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
CLI=ROOT/"target/debug/rockdock"
def export_rows(source,xml):
    subprocess.run([str(CLI),"export-xml",str(source),str(xml)],check=True,capture_output=True)
    return plistlib.loads(xml.read_bytes())["Playlists"]
def run(d,lib,kind):
    profile=d/kind;profile.mkdir();runtime=profile/"runtime";runtime.mkdir(mode=0o700)
    cap=profile/"capture.png"
    env=os.environ|{"HOME":str(profile),"XDG_CONFIG_HOME":str(profile/"config"),"XDG_CACHE_HOME":str(profile/"cache"),"XDG_RUNTIME_DIR":str(runtime),"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion","ROCKDOCK_QT_CAPTURE":str(cap),"ROCKDOCK_QT_CAPTURE_MODE":"playlist-drag-drop","ROCKDOCK_QT_FOLDER_CHOICE":json.dumps({"kind":kind,"playlist":"Fictional managed PID repeats"})}
    result=subprocess.run([str(BIN),str(lib)],env=env,capture_output=True,text=True,timeout=75)
    print(result.stdout,result.stderr);assert result.returncode==0,(kind,result.returncode)
    assert cap.stat().st_size>5000
    assert ("PLAYLIST_DRAG_HISTORICAL_DENIED" if kind=="historical" else "PLAYLIST_DRAG_COPY_PASS") in result.stderr
with tempfile.TemporaryDirectory(prefix="wapititune-playlist-drag-ui-") as tmp:
    root=Path(tmp);case=root/"fixture"
    subprocess.run([str(ROOT/"target/debug/examples/itl_native_managed_probe"),str(case)],check=True,capture_output=True)
    management=case/"management";lib=management/"Wapititune Library.itl"
    # Real protected native fixture nodes, created before the test baseline.
    for operation in (
        {"op":"create_playlist_folder","name":"Fictional protected folder","parent":None},
        {"op":"create_static_smart_playlist","name":"Fictional protected smart","rule":{"field":"year_greater_than","value":1990},"accept_frozen":True},
    ):
        edit=root/"fixture-edit.json";edit.write_text(json.dumps(operation))
        subprocess.run([str(CLI),"itl-edit-copy",str(lib),sha(lib),str(edit)],check=True,capture_output=True)
    old=sha(lib);marker=management/".Wapititune Library.itl.wapititune-edit-owner.json";oldmarker=sha(marker)
    before=root/"before.sqlite";subprocess.run([str(CLI),"import-itl-experimental",str(lib),str(before)],check=True,capture_output=True)
    baseline=export_rows(before,root/"before.xml")
    protected={p["Name"]:p for p in baseline if p["Name"] in ("Fictional protected folder","Fictional protected smart")}
    assert len(protected)==2
    expected=json.loads((case/"expected.json").read_text())
    original_list=next(p for p in expected["Playlists"] if p["Name"]=="Fictional managed PID repeats")
    members=original_list["Playlist Items"];assert len(members)==3 and members[0]==members[2]!=members[1]
    wanted=[members[1],*members]
    fixed={p:sha(p) for folder in (case/"fictional-originals",case/"Wapititune Media") for p in folder.rglob("*") if p.is_file()}
    fixed.update({p:sha(p) for p in management.glob("*.wapititune-copy-*.json")})
    historic=root/"historical.itl";shutil.copyfile(lib,historic)
    run(root,historic,"historical")
    assert sha(historic)==old and not (root/".historical.itl.wapititune-edit-owner.json").exists()
    legacy=root/"legacy.sqlite";subprocess.run([str(CLI),"import-itl-experimental",str(lib),str(legacy)],check=True,capture_output=True)
    run(root,legacy,"legacy")
    lists=export_rows(legacy,root/"legacy.xml")
    created=[p for p in lists if p["Name"]=="Fictional drag target"];assert len(created)==1 and created[0]["Playlist Items"]==wanted
    assert next(p for p in lists if p["Name"]==original_list["Name"])["Playlist Items"]==members
    for name,p in protected.items():
        assert next(x for x in lists if x["Name"]==name)==p
    assert sha(lib)==old and sha(marker)==oldmarker
    run(root,lib,"native")
    db=root/"native-after.sqlite";subprocess.run([str(CLI),"import-itl-experimental",str(lib),str(db)],check=True,capture_output=True)
    lists=export_rows(db,root/"native.xml")
    created=[p for p in lists if p["Name"]=="Fictional drag target"];assert len(created)==1 and created[0]["Playlist Items"]==wanted
    assert next(p for p in lists if p["Name"]==original_list["Name"])["Playlist Items"]==members
    for name,p in protected.items():
        assert next(x for x in lists if x["Name"]==name)==p
    assert json.loads(marker.read_text())["schema"]==2 and json.loads(marker.read_text())["sha256"]==sha(lib)!=old
    assert all(sha(p)==h for p,h in fixed.items())
    print("Playlist drag: actual pointer events, historical refusal, single + ordered multi-copy B-A-B-A, self/outside/folder/smart refusal, native/local persistence and source/ledger hashes preserved.")
