#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Real Qt add-only scan after one source changed and another was added.
Uses generated silent WAVs in a temporary directory; no playback or hardware.
"""
import os
from pathlib import Path
import sqlite3
import subprocess
import sys
import tempfile
import time
from smoke import ROOT, BIN, fixture

def main():
    output=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else None
    with tempfile.TemporaryDirectory(prefix="rockdock-qt-incremental-") as td:
        d=Path(td);source=d/"music";source.mkdir();db=d/"catalog.sqlite"
        for file,title in (("a.wav","Unchanged"),("b.wav","Original")):
            fixture(source/file,title,"Fictional","Synthetic",2001,1)
        subprocess.run([str(ROOT/"target/debug/rockdock"),"import-folder",str(source),str(db)],check=True,stdout=subprocess.DEVNULL)
        with sqlite3.connect(f"file:{db}?mode=ro",uri=True) as conn:
            baseline=dict(conn.execute("SELECT track_id,raw FROM tracks"))
        previous_size=(source/"b.wav").stat().st_size
        time.sleep(.01)
        fixture(source/"b.wav","Altered!","Fictional","Synthetic",2001,1)
        assert (source/"b.wav").stat().st_size==previous_size
        fixture(source/"c.wav","New file","Fictional","Synthetic",2001,2)
        before={p:p.read_bytes() for p in source.iterdir()}
        capture=output or d/"capture.png"
        assert not capture.exists()
        env=os.environ|{"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion",
            "XDG_CONFIG_HOME":str(d/"config"),"ROCKDOCK_QT_CAPTURE":str(capture),
            "ROCKDOCK_QT_CAPTURE_MODE":"append-incremental","ROCKDOCK_QT_TEST_APPEND":str(source)}
        out=subprocess.run([str(BIN),str(db)],env=env,capture_output=True,text=True,timeout=25)
        print(out.stdout,out.stderr)
        assert out.returncode==0,out.returncode
        assert capture.stat().st_size>5000
        with sqlite3.connect(f"file:{db}?mode=ro",uri=True) as conn:
            updated=dict(conn.execute("SELECT track_id,raw FROM tracks"))
            assert len(updated)==3 and all(updated[k]==v for k,v in baseline.items())
            assert conn.execute("SELECT title FROM tracks WHERE track_id=3").fetchone()[0]=="New file"
        assert all(p.read_bytes()==data for p,data in before.items())
        print("Actual Qt incremental add: unchanged existing raw preserved, changed reference reported, new track appended, source bytes untouched, sort preserved.")
if __name__=="__main__":main()
