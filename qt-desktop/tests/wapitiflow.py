#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Real Qt WapitiFlow synthetic 36k/6k metadata-only stress.
Run in private offscreen namespace. No media files, devices or network.
"""
import hashlib,os,pathlib,plistlib,sqlite3,subprocess,sys,tempfile,time
ROOT=pathlib.Path(__file__).resolve().parents[2]
CLI=ROOT/"target/debug/rockdock"
QT=ROOT/"qt-desktop/target/debug/rockdock-qt"
out=pathlib.Path(sys.argv[1]).resolve();out.mkdir(parents=True,exist_ok=True)
with tempfile.TemporaryDirectory(prefix="wapitiflow-36k-") as td:
    d=pathlib.Path(td);xml=d/"synthetic.xml";db=d/"synthetic.sqlite"
    tracks={}
    for i in range(36000):
        album=i//6
        tracks[str(i+1)]={"Track ID":i+1,"Persistent ID":f"{i+1:016X}","Name":f"Fictional track {i+1:05}","Artist":f"Fictional artist {album%256:03}","Album":f"Album {album:05}","Track Number":i%6+1,"Total Time":3000}
    xml.write_bytes(plistlib.dumps({"Library Persistent ID":"1234567890123456","Tracks":tracks,"Playlists":[]}));del tracks
    sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
    original=sha(xml);t=time.perf_counter()
    subprocess.run([str(CLI),"cache-build",str(xml),str(db)],check=True,capture_output=True,text=True)
    print("36k metadata index %.2f ms"%((time.perf_counter()-t)*1000))
    def fingerprint(path):
        h=hashlib.sha256()
        with sqlite3.connect(f"file:{path}?mode=ro",uri=True) as c:
            for row in c.execute("SELECT track_id,raw FROM tracks ORDER BY track_id"):h.update(repr(row).encode())
        return h.hexdigest()
    prior=fingerprint(db)
    capture=out/"wapitiflow-36k.png";assert not capture.exists()
    for name in ("runtime","config","cache","data"):(d/name).mkdir(mode=0o700)
    env=os.environ|{"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion","XDG_CONFIG_HOME":str(d/"config"),"XDG_CACHE_HOME":str(d/"cache"),"XDG_DATA_HOME":str(d/"data"),"XDG_RUNTIME_DIR":str(d/"runtime"),"ROCKDOCK_QT_CAPTURE_MODE":"wapitiflow","ROCKDOCK_QT_CAPTURE":str(capture)}
    p=subprocess.run([str(QT),str(db)],env=env,capture_output=True,text=True,timeout=45)
    print(p.stdout,p.stderr);assert p.returncode==0 and "WAPITIFLOW_GUI_OK" in (p.stdout+p.stderr),(p.returncode,p.stdout,p.stderr)
    assert capture.stat().st_size>5000 and sha(xml)==original and fingerprint(db)==prior
    print("WapitiFlow actual Qt 36k/6k metadata-only, source unchanged PASS")
