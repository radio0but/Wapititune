#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Synthetic actual OOBE copy/reference, invalid root refusal, confirmation cancel, preference success gate."""
import hashlib,json,os,subprocess,tempfile
from pathlib import Path
from urllib.parse import urlparse,unquote
from smoke import BIN,fixture

def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def session(d,source,action,initial,remember):
    home=d/"home";config=d/"config";cache=d/"cache";runtime=d/"runtime"
    for p in (home,config,cache,runtime):p.mkdir(exist_ok=True)
    runtime.chmod(0o700)
    cfg=config/"rockdock";cfg.mkdir(exist_ok=True)
    music=home/"Music";music.mkdir(exist_ok=True)
    (config/"user-dirs.dirs").write_text('XDG_MUSIC_DIR="$HOME/Music"\n')
    dest=music/"Wapititune/Wapititune Library.itl"
    cap=d/f"{action}.png";media=d/"External Media"
    prefs=cfg/"settings.json"
    if not prefs.exists():prefs.write_text(json.dumps({"version":1,"copy_files":initial,"media_parent":str(d),"media_name":"Previous Media"}))
    scenario=dict(source=str(source),dest=str(dest),parent=str(d),name=media.name,action=action,initialCopy=initial,remember=remember,expected=2)
    env=os.environ|{"HOME":str(home),"XDG_CONFIG_HOME":str(config),"XDG_CACHE_HOME":str(cache),"XDG_RUNTIME_DIR":str(runtime),"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion","ROCKDOCK_QT_CAPTURE":str(cap),"ROCKDOCK_QT_CAPTURE_MODE":"itl-first-managed","ROCKDOCK_QT_FOLDER_CHOICE":json.dumps(scenario)}
    result=subprocess.run([str(BIN)],env=env,capture_output=True,text=True,timeout=70)
    print(result.stdout,result.stderr)
    assert result.returncode==0,(action,result.returncode)
    assert cap.stat().st_size>5000
    return dest,media,prefs

with tempfile.TemporaryDirectory(prefix="wapititune-first-import-") as tmp:
    root=Path(tmp);source=root/"source";source.mkdir()
    a=source/"a.wav";b=source/"b.wav"
    fixture(a,"Fictional A","Synthetic","Album",2001,1)
    fixture(b,"Fictional B","Synthetic","Album",2001,2)
    original={p:sha(p) for p in (a,b)}
    for action,initial,remember in (("copy",False,True),("copy",False,False),("reference",True,True),("reference",True,False)):
        d=root/f"{action}-{remember}";d.mkdir()
        dest,media,prefs=session(d,source,"cancel",initial,False)
        management=dest.parent
        empty_marker=management/".wapititune-empty-owner.json"
        assert dest.is_file() and empty_marker.is_file()
        old=sha(dest);old_marker=sha(empty_marker)
        assert not media.exists()
        assert json.loads(prefs.read_text())["copy_files"]==initial
        dest,media,prefs=session(d,source,"cancel",initial,False)
        assert sha(dest)==old and sha(empty_marker)==old_marker
        assert not media.exists()
        dest,media,prefs=session(d,source,action,initial,remember)
        assert sha(dest)!=old and not empty_marker.exists()
        assert json.loads(prefs.read_text())["copy_files"]==(action=="copy" if remember else initial)
        assert all(sha(p)==h for p,h in original.items())
        assert any(sha(p)==old for p in management.glob(".*.itl")), "exact empty recovery revision"
        marker=json.loads((management/".Wapititune Library.itl.wapititune-edit-owner.json").read_text())
        assert marker["sha256"]==sha(dest)
        if action=="copy":
            ledger=management/f".Wapititune Library.itl.wapititune-copy-{marker['managed_copy_ledger_sha256']}.json"
            assert sha(ledger)==marker["managed_copy_ledger_sha256"]
            entries=json.loads(ledger.read_text())["entries"]
            assert len(entries)==2
            for e in entries:
                copied=Path(unquote(urlparse(e["copy_uri"]).path))
                assert copied.is_relative_to(media) and sha(copied)==e["sha256"] and e["sha256"] in original.values()
            assert len(list(media.rglob("*.wav")))==2
        else:assert not media.exists()
    print("Synthetic first ITL OOBE: explicit reference/copy, invalid source root refusal, confirmation cancellation, exact hashes, verified output and remember only on commit.")
