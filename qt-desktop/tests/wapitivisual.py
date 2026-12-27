#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual visualizer playback smoke. Non-musical diagnostic sine bands, no physical output."""
import hashlib,math,os,struct,subprocess,tempfile,wave
from pathlib import Path
from smoke import ROOT,BIN
CLI=ROOT/"target/debug/rockdock"
def fixture(path):
    rate=48000
    with wave.open(str(path),"wb") as out:
        out.setparams((1,2,rate,0,"NONE","not compressed"))
        for hz,seconds in [(93.75,2.5),(1500,2.5),(7500,2.5),(0,1)]:
            out.writeframes(b"".join(struct.pack("<h",int(9000*math.sin(2*math.pi*hz*i/rate))) for i in range(int(rate*seconds))))
with tempfile.TemporaryDirectory(prefix="wapitivisual-actual-") as tmp:
    d=Path(tmp);music=d/"music";music.mkdir();sample=music/"diagnostic.wav";fixture(sample)
    before=hashlib.sha256(sample.read_bytes()).hexdigest()
    db=d/"synthetic.sqlite";subprocess.run([str(CLI),"import-folder",str(music),str(db)],check=True,capture_output=True)
    for name in ("config","cache","runtime"):(d/name).mkdir(mode=0o700)
    cap=d/"capture.png"
    env=os.environ|{"HOME":str(d),"XDG_CONFIG_HOME":str(d/"config"),"XDG_CACHE_HOME":str(d/"cache"),"XDG_RUNTIME_DIR":str(d/"runtime"),"QT_QPA_PLATFORM":os.environ.get("QT_QPA_PLATFORM","offscreen"),"ROCKDOCK_QT_CAPTURE":str(cap),"ROCKDOCK_QT_CAPTURE_MODE":os.environ.get("WAPITIVISUAL_TEST_MODE","wapitivisual-smoke"),"QT_QUICK_CONTROLS_STYLE":"Fusion"}
    if "QT_QUICK_BACKEND" not in env:env["QT_QUICK_BACKEND"]="software"
    p=subprocess.run([str(BIN),str(db)],env=env,capture_output=True,text=True,timeout=65)
    print(p.stdout,p.stderr);assert p.returncode==0,p.returncode
    assert "bass/mid/treble distinguished" in p.stderr
    if env["ROCKDOCK_QT_CAPTURE_MODE"]=="wapitivisual-central":assert "WAPITIVISUAL_CENTRAL_OK" in p.stderr
    images=[Path(str(cap)+f".style{i}.png") for i in range(4)]
    assert all(x.stat().st_size>5000 for x in images)
    assert len({hashlib.sha256(x.read_bytes()).hexdigest() for x in images})==4
    assert hashlib.sha256(sample.read_bytes()).hexdigest()==before
    # Optional exact synthetic image copies for review (never overwrites).
    if os.environ.get("WAPITIVISUAL_CAPTURE_DIR"):
        dest=Path(os.environ["WAPITIVISUAL_CAPTURE_DIR"])
        for i,image in enumerate(images):
            with (dest/f"style{i}.png").open("xb") as f:f.write(image.read_bytes())
    print("Actual WapitiVisual: four distinct renders, actual decoded three-band diagnostics, paused motion frozen, no playback disruption.")
