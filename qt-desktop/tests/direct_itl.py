#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Native Qt direct-ITL consultation test on fabricated records only."""
import hashlib,json,os,pathlib,subprocess,sys,tempfile
root=pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0,str(root/'tests'))
from synthetic_itl import make_fixture
with tempfile.TemporaryDirectory(prefix='wapititune-direct-qt-') as tmp:
    d=pathlib.Path(tmp);library=d/'iTunes';library.mkdir()
    src=library/'iTunes Library.itl'
    src.write_bytes(make_fixture([(1,'Fictional A','Artist','Album','C:\\Music\\A.wav'),(2,'Fictional B','Artist','Album','C:\\Music\\B.wav')],[1,2,1]))
    before=hashlib.sha256(src.read_bytes()).hexdigest()
    (d/'config').mkdir();(d/'cache').mkdir()
    capture=d/'direct.png'
    env=dict(os.environ,QT_QPA_PLATFORM='offscreen',QT_QUICK_BACKEND='software',XDG_CONFIG_HOME=str(d/'config'),XDG_CACHE_HOME=str(d/'cache'),ROCKDOCK_QT_CAPTURE=str(capture),ROCKDOCK_QT_CAPTURE_MODE='direct-itl')
    exe=root/'qt-desktop/target/debug/rockdock-qt'
    for input_path in (src,library):
        p=subprocess.run([str(exe),str(input_path)],env=env,capture_output=True,text=True,timeout=30)
        print(p.stdout,p.stderr)
        assert p.returncode==0,(p.stdout,p.stderr)
        assert capture.exists()
    cached=list((d/'cache').rglob('*.sqlite'))
    assert len(cached)==1 and cached[0].stat().st_mode&0o777==0o400
    (d/"config-mapped").mkdir()
    env["XDG_CONFIG_HOME"]=str(d/"config-mapped")
    env["ROCKDOCK_QT_CAPTURE_MODE"]="direct-itl-mapped"
    env["ROCKDOCK_QT_FOLDER_CHOICE"]=str(src)
    try:
        p=subprocess.run([str(exe),"--choose-library"],env=env,capture_output=True,text=True,timeout=15)
    except subprocess.TimeoutExpired as e:
        print("mapping timeout",e.stdout,e.stderr);raise
    print(p.stdout,p.stderr)
    assert p.returncode==0,(p.stdout,p.stderr)
    assert len(list((d/'cache').rglob('*.sqlite')))==2
    assert hashlib.sha256(src.read_bytes()).hexdigest()==before
    print('Native Qt direct file/folder, readonly guards, one cached index and source unchanged.')
