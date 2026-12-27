#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual virtual triage/lab/Android selections, metadata only, no writes."""
import tempfile,os,plistlib,subprocess,pathlib,hashlib
from smoke import ROOT,BIN
with tempfile.TemporaryDirectory(prefix="wapititune-continuous-dialogs-") as tmp:
    d=pathlib.Path(tmp);xml=d/"fixture.xml";db=d/"catalog.sqlite"
    rows={str(i):{"Track ID":i,"Persistent ID":f"{i:016X}","Name":f"Fictional {i:03}","Artist":f"Artist {i:03}","Album":f"Album {i:03}","Genre":"Rock","Kind":"WAV audio file","Location":(d/f"absent-{i}.wav").as_uri()} for i in range(1,221)}
    xml.write_bytes(plistlib.dumps({"Library Persistent ID":"1234567890123456","Tracks":rows,"Playlists":[{"Name":"Synthetic endpoints","Playlist Persistent ID":"0000000000000123","Playlist Items":[{"Track ID":1},{"Track ID":220},{"Track ID":1}]}]}))
    subprocess.run([str(ROOT/"target/debug/rockdock"),"cache-build",str(xml),str(db)],check=True,stdout=subprocess.DEVNULL)
    before={p:hashlib.sha256(p.read_bytes()).hexdigest() for p in (xml,db)}
    env=os.environ|{"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion","XDG_CONFIG_HOME":str(d/"config"),"ROCKDOCK_QT_CAPTURE_MODE":"continuous-dialogs","ROCKDOCK_QT_CAPTURE":str(d/"capture.png")}
    r=subprocess.run([str(BIN),str(db)],env=env,capture_output=True,text=True,timeout=45)
    print(r.stdout,r.stderr);assert r.returncode==0,r.returncode
    assert "Continuous triage and lab selectors" in r.stderr and "Android continuous rows" in r.stderr
    assert all(hashlib.sha256(p.read_bytes()).hexdigest()==h for p,h in before.items())
    assert not list(d.glob("*.wav"))
    print("Actual continuous triage, lab and Android selectors; no destination, device, media or source mutation PASS")
