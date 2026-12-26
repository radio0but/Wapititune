#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Native Qt chooser startup, recent library click, independent empty creation
and XML export. All libraries synthetic, empty, isolated preference directory."""
import json
import os
from pathlib import Path
import plistlib
import sqlite3
import subprocess
import sys
import tempfile
from smoke import ROOT,BIN

def main():
    first_capture=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else None
    second_capture=Path(sys.argv[2]).resolve() if len(sys.argv)>2 else None
    with tempfile.TemporaryDirectory(prefix="rockdock-chooser-") as td:
        d=Path(td);a=d/"first.sqlite";b=d/"second.sqlite";c=d/"third.sqlite";xml=d/"third.xml"
        cli=ROOT/"target/debug/rockdock"
        for file,name in [(a,"First sample"),(b,"Second sample")]:
            subprocess.run([str(cli),"create-library",str(file),name],check=True)
        old={p:p.read_bytes() for p in [a,b]}
        config=d/"config"/"rockdock";config.mkdir(parents=True);prefs=config/"settings.json"
        prefs.write_text(json.dumps({"version":1,"library_name":"Second sample","copy_files":False,"media_parent":str(d),"media_name":"RockDock Media","last_catalog":str(b),
            "recent_libraries":[{"path":str(b),"name":"Second sample"},{"path":str(a),"name":"First sample"}]}))
        env=os.environ|{"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion","XDG_CONFIG_HOME":str(d/"config")}
        for mode,capture in [("library-chooser",first_capture or d/"chooser.png"),("library-cancel",d/"cancel.png"),("library-switch",second_capture or d/"switch.png")]:
            assert not capture.exists()
            childenv=env|{"ROCKDOCK_QT_CAPTURE":str(capture),"ROCKDOCK_QT_CAPTURE_MODE":mode,"ROCKDOCK_QT_TEST_EMPTY":str(c),"ROCKDOCK_QT_TEST_EXPORT":str(xml)}
            args=[str(cli),"gui","--choose-library"] if mode=="library-cancel" else [str(BIN),"--choose-library"]
            out=subprocess.run(args,env=childenv,capture_output=True,text=True,timeout=25)
            print(out.stdout,out.stderr)
            assert out.returncode==0,out.returncode
            assert capture.stat().st_size>5000
        assert all(p.read_bytes()==v for p,v in old.items())
        saved=json.loads(prefs.read_text());assert saved["last_catalog"]==str(c) and saved["library_name"]=="Third sample"
        assert [r["name"] for r in saved["recent_libraries"]]==["Third sample","Second sample","First sample"]
        root=plistlib.loads(xml.read_bytes())
        assert root["RockDock Library Name"]=="Third sample" and root["Tracks"]=={}
        with sqlite3.connect(f"file:{c}?mode=ro",uri=True) as conn:assert conn.execute("SELECT COUNT(*) FROM tracks").fetchone()[0]==0
        print("Native chooser: explicit startup, real recent click, independent named empty library, recent profiles persisted, XML export, previous catalog bytes unchanged.")
if __name__=="__main__":main()
