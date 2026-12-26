#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual Qt native-folder dialogs on generated silent media, no device/real library.
Run after integrated debug CLI and Qt build; invoke inside isolated no-network bwrap.
"""
import hashlib,json,os,subprocess,tempfile
from pathlib import Path
from smoke import ROOT,BIN,fixture

def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
with tempfile.TemporaryDirectory(prefix='wapititune-native-folder-ui-') as tmp:
    d=Path(tmp);source=d/'music';source.mkdir();management=d/'library';management.mkdir()
    for i in range(1,4):fixture(source/f'{i}.wav',f'Fictional track {i}','Synthetic','Album',2000,i)
    dest=management/'Wapititune Library.itl';cli=ROOT/'target/debug/rockdock'
    subprocess.run([str(cli),'create-itl-experimental',str(source),str(dest)],check=True,capture_output=True)
    initial=sha(dest);media={p:sha(p) for p in source.iterdir()}
    def run(mode,library):
        profile=d/mode;profile.mkdir();cfg=profile/'config';cache=profile/'cache';runtime=profile/'runtime';cfg.mkdir();cache.mkdir();runtime.mkdir(mode=0o700)
        cap=profile/'capture.png'
        env=os.environ|{'HOME':str(profile),'XDG_CONFIG_HOME':str(cfg),'XDG_CACHE_HOME':str(cache),'XDG_RUNTIME_DIR':str(runtime),'QT_QPA_PLATFORM':'offscreen','QT_QUICK_BACKEND':'software','QT_QUICK_CONTROLS_STYLE':'Fusion','ROCKDOCK_QT_CAPTURE':str(cap),'ROCKDOCK_QT_CAPTURE_MODE':mode}
        result=subprocess.run([str(BIN),str(library)],env=env,capture_output=True,text=True,timeout=90)
        print(result.stdout,result.stderr);assert result.returncode==0,(result.returncode,result.stdout,result.stderr)
        assert cap.stat().st_size>5000
    run('native-itl-folders',dest)
    backups=sorted(management.glob('.wapititune-edit-backup-*.itl'))
    assert len(backups)==7 and any(sha(p)==initial for p in backups),backups
    assert sha(dest)!=initial and all(sha(p)==digest for p,digest in media.items())
    # Unmarked copy is an external/historical library; both Qt UI and engine
    # refuse writes through its direct index, even though readable folder flags exist.
    copy=d/'external-readonly.itl';copy.write_bytes(dest.read_bytes());before=sha(copy)
    run('native-itl-folders-readonly',copy);assert sha(copy)==before
    print('PASS owned native folder dialogs: nested order, duplicate list, parent-first move, rename, cycle refusal; historical copy untouched.')
