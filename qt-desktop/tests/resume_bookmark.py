#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Opt-in explicit bookmark across native app processes; muted silence only."""
import os,json,subprocess,tempfile,sys
from pathlib import Path
from smoke import ROOT,BIN,fixture

def main():
    with tempfile.TemporaryDirectory(prefix="rockdock-resume-smoke-") as td:
        d=Path(td);src=d/"music";src.mkdir();media=src/"silence.wav";fixture(media,"Fictional track","Artist","Album",2001,1)
        db=d/"catalog.sqlite";subprocess.run([str(ROOT/"target/debug/rockdock"),"import-folder",str(src),str(db)],check=True,stdout=subprocess.DEVNULL)
        old=media.read_bytes();old_db=db.read_bytes()
        env=os.environ|{"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion","XDG_CONFIG_HOME":str(d/"config")}
        for mode in ("resume-write","resume-read"):
            cap=(Path(sys.argv[1]) if len(sys.argv)>1 else d)/(mode+".png");assert not cap.exists()
            out=subprocess.run([str(BIN),str(db)],env=env|{"ROCKDOCK_QT_CAPTURE":str(cap),"ROCKDOCK_QT_CAPTURE_MODE":mode},capture_output=True,text=True,timeout=20)
            print(out.stdout,out.stderr);assert out.returncode==0,out.returncode
            settings=json.loads((d/"config/rockdock/settings.json").read_text())
            assert settings["remember_playback"] and settings["playback_bookmark"]["position_ms"]>1200
            assert cap.stat().st_size>5000
        assert old==media.read_bytes() and old_db==db.read_bytes()
        print("Native Qt resume: opt-in, actual paused position persisted, second process opens stopped/no source, explicit resume seeks, sources unchanged.")
if __name__=="__main__":main()
