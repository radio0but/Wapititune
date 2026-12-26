#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual isolated Qt missing-file recovery; fabricated silent media only."""
import hashlib, os, plistlib, subprocess, tempfile
from pathlib import Path
from smoke import ROOT, BIN, fixture

def digest(path): return hashlib.sha256(path.read_bytes()).hexdigest()

with tempfile.TemporaryDirectory(prefix="wapititune-missing-playback-") as tmp:
    d=Path(tmp); files=[d/n for n in ("A.wav","missing.wav","C.wav")]
    fixture(files[0],"A first","Fictional","Synthetic",2000,1)
    fixture(files[2],"C next","Fictional","Synthetic",2000,3)
    tracks={str(i):{"Track ID":i,"Persistent ID":f"{i:016X}","Name":name,
        "Artist":"Fictional","Album":"Synthetic","Kind":"WAV audio file",
        "Location":f.as_uri(),"Total Time":3000}
        for i,(name,f) in enumerate(zip(("A first","B missing","C next"),files),1)}
    xml=d/"library.xml";db=d/"catalog.sqlite"
    xml.write_bytes(plistlib.dumps({"Library Persistent ID":"ABCDEF0000000001","Tracks":tracks,"Playlists":[]}))
    subprocess.run([str(ROOT/"target/debug/rockdock"),"cache-build",str(xml),str(db)],check=True,stdout=subprocess.DEVNULL)
    before={p:digest(p) for p in (files[0],files[2],xml,db)}
    cap=d/"missing-dialog.png";runtime=d/"runtime";runtime.mkdir(mode=0o700)
    env=os.environ|{"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion","XDG_CONFIG_HOME":str(d/"config"),"XDG_CACHE_HOME":str(d/"cache"),"XDG_RUNTIME_DIR":str(runtime),"ROCKDOCK_QT_CAPTURE":str(cap),"ROCKDOCK_QT_CAPTURE_MODE":"missing-playback"}
    result=subprocess.run([str(BIN),str(db)],env=env,capture_output=True,text=True,timeout=25)
    print(result.stdout,result.stderr)
    assert result.returncode==0 and "WAPITITUNE_MISSING_PLAYBACK_OK" in result.stderr,result.returncode
    assert cap.stat().st_size>5000 and not files[1].exists()
    assert all(digest(p)==old for p,old in before.items())
    print("Missing-file modal, prior playing scope, queue recovery and original source/catalog hashes PASS")
