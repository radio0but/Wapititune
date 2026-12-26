#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Qt managed-add confirmation and copy. Temporary silent fixtures only."""
import hashlib, json, os, sqlite3, subprocess, sys, tempfile
from pathlib import Path
from urllib.parse import unquote, urlsplit
from smoke import ROOT, BIN, fixture

def sha(path): return hashlib.sha256(path.read_bytes()).hexdigest()
def main():
    outdir=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else None
    with tempfile.TemporaryDirectory(prefix="rockdock-managed-qt-") as td:
        d=Path(td);source=d/"source";source.mkdir();db=d/"catalog.sqlite"
        a=source/"old.wav";b=source/"new.wav"
        fixture(a,"Original","Fictional","Synthetic",2001,1)
        cli=ROOT/"target/debug/rockdock"
        subprocess.run([str(cli),"import-folder",str(source),str(db)],check=True,stdout=subprocess.DEVNULL)
        with sqlite3.connect(f"file:{db}?mode=ro",uri=True) as conn:
            baseline=conn.execute("SELECT raw FROM tracks").fetchone()[0]
        fixture(b,"New silent media","Fictional","Synthetic",2001,2)
        before={p:sha(p) for p in (a,b)}
        cfg=d/"config/rockdock";cfg.mkdir(parents=True)
        settings={"version":1,"copy_files":True,"media_parent":str(d),"media_name":"RockDock Media"}
        (cfg/"settings.json").write_text(json.dumps(settings))
        media=d/"RockDock Media"
        env=os.environ|{"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion",
            "XDG_CONFIG_HOME":str(d/"config"),"ROCKDOCK_QT_TEST_APPEND":str(source)}
        for mode in ("append-managed-options","append-managed"):
            cap=(outdir or d)/(mode+".png");assert not cap.exists()
            out=subprocess.run([str(BIN),str(db)],env=env|{"ROCKDOCK_QT_CAPTURE":str(cap),"ROCKDOCK_QT_CAPTURE_MODE":mode},
                capture_output=True,text=True,timeout=25)
            print(out.stdout,out.stderr);assert out.returncode==0,out.returncode
            assert cap.stat().st_size>5000
            if mode.endswith("options"):assert not media.exists()
        with sqlite3.connect(f"file:{db}?mode=ro",uri=True) as conn:
            rows=conn.execute("SELECT raw FROM tracks ORDER BY track_id").fetchall()
        assert len(rows)==2 and rows[0][0]==baseline
        copied=json.loads(rows[1][0]);path=Path(unquote(urlsplit(copied["Location"]).path))
        assert path.is_relative_to(media/"Ajouts") and path.name==b.name
        assert copied["RockDock Copy SHA256"]==sha(path)==before[b]
        assert all(sha(p)==digest for p,digest in before.items())
        out=subprocess.check_output([str(cli),"append-folder-copy",str(db),str(source),str(media)],text=True)
        repeat=json.loads(out);assert repeat["added"]==0 and repeat["unchanged"]==2 and repeat["batch"] is None,repeat
        assert len(list((media/"Ajouts").iterdir()))==1
        print("Actual Qt managed append: preference selected, real OK click, one SHA-256 verified copy, source hashes/catalog preserved, CLI repeat creates no batch.")
if __name__=="__main__": main()
