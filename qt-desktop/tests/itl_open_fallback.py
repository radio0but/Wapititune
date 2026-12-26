#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual isolated Qt diagnostic and XML chooser; synthetic ITLs only."""
import hashlib,os,pathlib,struct,subprocess,sys,tempfile
root=pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0,str(root/'tests'))
from synthetic_itl import make_fixture
with tempfile.TemporaryDirectory(prefix='wapititune-fallback-qt-') as tmp:
    d=pathlib.Path(tmp)
    fixture=make_fixture([(1,'Fictional A','Artist','Album','C:/Music/A.wav'),(2,'Fictional B','Artist','Album','C:/Music/B.wav')],[1,2,1])
    original=d/'prior.itl';original.write_bytes(fixture)
    unknown=d/'unknown.itl';raw=bytearray(fixture);version=b'12.13.12.3';raw[16]=len(version);raw[17:17+len(version)]=version;unknown.write_bytes(raw)
    invalid=d/'invalid.itl';raw=bytearray(fixture);struct.pack_into('>I',raw,48,1);invalid.write_bytes(raw)
    sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
    before={p:sha(p) for p in (original,unknown,invalid)}
    exe=root/'qt-desktop/target/debug/rockdock-qt'
    for mode,bad in [('version',unknown),('structure',invalid)]:
        config=d/(mode+'-config');cache=d/(mode+'-cache');config.mkdir();cache.mkdir()
        capture=d/(mode+'.png')
        env=dict(os.environ,QT_QPA_PLATFORM='offscreen',QT_QUICK_BACKEND='software',QT_QUICK_CONTROLS_STYLE='Fusion',
            XDG_CONFIG_HOME=str(config),XDG_CACHE_HOME=str(cache),ROCKDOCK_QT_CAPTURE=str(capture),
            ROCKDOCK_QT_CAPTURE_MODE='itl-open-fallback-'+mode,ROCKDOCK_QT_FOLDER_CHOICE=str(bad))
        p=subprocess.run([str(exe),str(original)],env=env,capture_output=True,text=True,timeout=30)
        print(p.stdout,p.stderr)
        assert p.returncode==0 and capture.exists(),(mode,p.returncode)
        indexes=list(cache.rglob('*.sqlite'))
        assert len(indexes)==1 and indexes[0].stat().st_mode&0o777==0o400
        assert all(sha(p)==old for p,old in before.items())
    print('Native Qt unsupported/structure fallback, cancel and XML chooser, source hashes and no new index verified.')
