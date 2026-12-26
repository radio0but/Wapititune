#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Real Qt owned ITL append menu/drop/no-op and copy preference guard.
All files are generated silent WAV fixtures in an isolated XDG profile.
Run with compiled core and Qt debug executables available.
"""
import hashlib,json,os,subprocess,tempfile
from pathlib import Path
from smoke import ROOT,BIN,fixture

def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
with tempfile.TemporaryDirectory(prefix='wapititune-native-append-ui-') as tmp:
    d=Path(tmp);source=d/'music';source.mkdir();extra=d/'drop';extra.mkdir();management=d/'library';management.mkdir()
    a=source/'a.wav';b=source/'b.wav';c=extra/'c.wav';dest=management/'Wapititune Library.itl'
    fixture(a,'Original fictional','Synthetic','Album',2001,1)
    cli=ROOT/'target/debug/rockdock';qt=BIN
    subprocess.run([str(cli),'create-itl-experimental',str(source),str(dest)],check=True,capture_output=True)
    initial=sha(dest)
    fixture(b,'Added by reference','Synthetic','Album',2001,2);fixture(c,'Added via drop','Other fictional','Other album',2002,1)
    before={p:sha(p) for p in (a,b,c)}
    cfg=d/'config/rockdock';cfg.mkdir(parents=True);cache=d/'cache';cache.mkdir();runtime=d/'runtime';runtime.mkdir(mode=0o700)
    (cfg/'settings.json').write_text(json.dumps({'version':1,'copy_files':True,'media_parent':str(d),'media_name':'Not to be created'}))
    cap=d/'capture.png'
    env=os.environ|{'HOME':str(d),'XDG_CONFIG_HOME':str(d/'config'),'XDG_CACHE_HOME':str(cache),'XDG_RUNTIME_DIR':str(runtime),'QT_QPA_PLATFORM':'offscreen','QT_QUICK_BACKEND':'software','QT_QUICK_CONTROLS_STYLE':'Fusion','ROCKDOCK_QT_CAPTURE':str(cap),'ROCKDOCK_QT_CAPTURE_MODE':'native-itl-append','ROCKDOCK_QT_TEST_APPEND':str(source),'ROCKDOCK_QT_DROP_PAYLOAD':json.dumps([c.as_uri()])}
    p=subprocess.run([str(qt),str(dest)],env=env,capture_output=True,text=True,timeout=60)
    print(p.stdout,p.stderr);assert p.returncode==0,(p.returncode,p.stdout,p.stderr)
    assert cap.stat().st_size>5000
    backups=sorted(management.glob('.wapititune-edit-backup-*.itl'))
    assert len(backups)==2 and any(sha(p)==initial for p in backups),backups
    assert sha(dest)!=initial and not (d/'Not to be created').exists()
    assert all(sha(p)==digest for p,digest in before.items())
    print('Actual Qt native ITL append: copy preference preserved until explicit reference switch; folder and native drop; duplicate no-op creates no backup; original media hashes intact.')
