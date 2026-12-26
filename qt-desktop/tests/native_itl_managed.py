#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual desktop drop confirms managed native ITL copy, cancel/no-op.
Synthetic silence only, temporary isolated XDG profile, no physical hardware.
Requires compiled CLI and Qt debug binaries.
"""
import hashlib,json,os,subprocess,tempfile
from pathlib import Path
from smoke import ROOT,BIN,fixture

def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
with tempfile.TemporaryDirectory(prefix="wapititune-native-managed-ui-") as tmp:
    d=Path(tmp);source=d/"music";source.mkdir();extra=d/"drop";extra.mkdir();management=d/"library";management.mkdir()
    a=source/"a.wav";b=extra/"b.wav";dest=management/"Wapititune Library.itl";media=d/"Wapititune Media"
    fixture(a,"Original fictional","Synthetic","Album",2001,1)
    cli=ROOT/"target/debug/rockdock";qt=BIN
    subprocess.run([str(cli),"create-itl-experimental",str(source),str(dest)],check=True,capture_output=True)
    initial=sha(dest);fixture(b,"Managed fictional","Synthetic","Album",2001,2)
    before={p:sha(p) for p in (a,b)}
    cfg=d/"config/rockdock";cfg.mkdir(parents=True);cache=d/"cache";cache.mkdir();runtime=d/"runtime";runtime.mkdir(mode=0o700)
    (cfg/"settings.json").write_text(json.dumps({"version":1,"copy_files":True,"media_parent":str(d),"media_name":media.name}))
    cap=d/"capture.png"
    env=os.environ|{"HOME":str(d),"XDG_CONFIG_HOME":str(d/"config"),"XDG_CACHE_HOME":str(cache),"XDG_RUNTIME_DIR":str(runtime),"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion","ROCKDOCK_QT_CAPTURE":str(cap),"ROCKDOCK_QT_CAPTURE_MODE":"native-itl-managed","ROCKDOCK_QT_DROP_PAYLOAD":json.dumps([b.as_uri()])}
    proc=subprocess.run([str(qt),str(dest)],env=env,capture_output=True,text=True,timeout=65)
    print(proc.stdout,proc.stderr);assert proc.returncode==0,(proc.returncode,proc.stdout,proc.stderr)
    assert cap.stat().st_size>5000
    backups=list(management.glob(".wapititune-edit-backup-*.itl"));assert len(backups)==1 and sha(backups[0])==initial,backups
    marker=json.loads((management/".Wapititune Library.itl.wapititune-edit-owner.json").read_text())
    assert marker["schema"]==2 and marker["sha256"]==sha(dest)
    ledger_file=management/f".Wapititune Library.itl.wapititune-copy-{marker['managed_copy_ledger_sha256']}.json"
    assert sha(ledger_file)==marker["managed_copy_ledger_sha256"]
    ledger=json.loads(ledger_file.read_text());assert len(ledger["entries"])==1
    from urllib.parse import urlparse,unquote
    entry=ledger["entries"][0];copied=Path(unquote(urlparse(entry["copy_uri"]).path))
    assert copied.is_relative_to(media) and sha(copied)==before[b] and entry["sha256"]==before[b]
    assert len(list(media.rglob("*.wav")))==1
    assert all(sha(p)==digest for p,digest in before.items())
    print("Actual native ITL managed Qt: one confirmed copy, cancellation and duplicate no-op produced no extra backups, verified original and copy hashes.")
