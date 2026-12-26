#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual Qt frozen smart list preview/confirmation, synthetic silent media only.
Run in isolated offscreen namespace after integrated debug CLI and Qt build.
"""
import hashlib,os,subprocess,tempfile,plistlib
from pathlib import Path
from smoke import ROOT,BIN,fixture

def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
with tempfile.TemporaryDirectory(prefix='wapititune-native-static-smart-ui-') as tmp:
    d=Path(tmp);source=d/'music';source.mkdir();management=d/'library';management.mkdir()
    for i,year in enumerate((1980,2005,2010),1):fixture(source/f'{i}.wav',f'Synthetic {i}','Fictional artist','Synthetic album',year,i)
    dest=management/'Wapititune Library.itl';cli=ROOT/'target/debug/rockdock'
    subprocess.run([str(cli),'create-itl-experimental',str(source),str(dest)],check=True,capture_output=True)
    initial=sha(dest);media={p:sha(p) for p in source.iterdir()}
    def run(mode,library):
        profile=d/mode;profile.mkdir();cfg=profile/'config';cache=profile/'cache';runtime=profile/'runtime';cfg.mkdir();cache.mkdir();runtime.mkdir(mode=0o700)
        cap=profile/'capture.png';env=os.environ|{'HOME':str(profile),'XDG_CONFIG_HOME':str(cfg),'XDG_CACHE_HOME':str(cache),'XDG_RUNTIME_DIR':str(runtime),'QT_QPA_PLATFORM':'offscreen','QT_QUICK_BACKEND':'software','QT_QUICK_CONTROLS_STYLE':'Fusion','ROCKDOCK_QT_CAPTURE':str(cap),'ROCKDOCK_QT_CAPTURE_MODE':mode,'ROCKDOCK_QT_TEST_EXPORT':str(profile/'snapshot.xml')}
        result=subprocess.run([str(BIN),str(library)],env=env,capture_output=True,text=True,timeout=90);print(result.stdout,result.stderr);assert result.returncode==0,(result.returncode,result.stdout,result.stderr);assert cap.stat().st_size>5000
    run('native-itl-static-smart',dest)
    backups=sorted(management.glob('.wapititune-edit-backup-*.itl'));assert len(backups)==3 and any(sha(p)==initial for p in backups),backups
    assert sha(dest)!=initial and all(sha(p)==digest for p,digest in media.items())
    copy=d/'historical.itl';copy.write_bytes(dest.read_bytes());before=sha(copy);run('native-itl-static-smart-readonly',copy);assert sha(copy)==before
    report=plistlib.loads((d/'native-itl-static-smart-readonly'/'snapshot.xml').read_bytes())
    assert len(report['Playlists'])==1 and report['Playlists'][0]['Name']=='Reviewed frozen year'
    assert len(report['Playlists'][0]['Playlist Items'])==3 and isinstance(report['Playlists'][0]['Smart Info'],bytes) and isinstance(report['Playlists'][0]['Smart Criteria'],bytes)
    print('PASS actual Qt native static preview count/stale rejection/confirmation, frozen membership after metadata change, no historical/media writes.')
