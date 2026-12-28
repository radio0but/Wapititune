#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Smoke test the actual built app against the KDE Platform, not SDK.
Uses only synthetic silence and an independent generated ITL. Nothing is
installed. Network, GPU, physical sound and unrelated host paths are disabled.
"""
import argparse, hashlib, os, pathlib, plistlib, subprocess, tempfile, wave
p=argparse.ArgumentParser(description=__doc__)
p.add_argument("build",type=pathlib.Path)
a=p.parse_args()
build=a.build.resolve()
assert (build/"metadata").is_file() and (build/"files/bin/rockdock-qt").is_file()
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
with tempfile.TemporaryDirectory(prefix="wapititune-device-qt-smoke-") as td:
    d=pathlib.Path(td).resolve()
    (d/"synthetic-fixture.marker").write_text("Wapititune synthetic silence test only\n")
    m=d/"source";m.mkdir()
    itldir=d/"ai-target";itldir.mkdir()
    for folder in ("config","cache","data","runtime"):
        (d/folder).mkdir(mode=0o700)
    for filename in ("a.wav","b.wav","c.wav"):
        with wave.open(str(m/filename),"wb") as w:
            w.setnchannels(1);w.setsampwidth(2);w.setframerate(8000);w.writeframes(b"\x00\x00"*8000)
    media={f:sha(f) for f in m.iterdir()}
    base=["flatpak","build","--runtime","--readonly","--die-with-parent","--unshare=network","--unshare=ipc",
          "--nosocket=pulseaudio","--nosocket=wayland","--nosocket=x11","--nodevice=dri",
          "--nofilesystem=host:reset","--nofilesystem=xdg-music","--nofilesystem=/run/media","--nofilesystem=/media","--nofilesystem=/mnt",
          f"--bind-mount={d}={d}",f"--env=HOME={d}",f"--env=XDG_CONFIG_HOME={d/'config'}",f"--env=XDG_CACHE_HOME={d/'cache'}",
          f"--env=XDG_DATA_HOME={d/'data'}",f"--env=XDG_RUNTIME_DIR={d/'runtime'}",
          "--env=QT_QPA_PLATFORM=offscreen","--env=QT_QUICK_BACKEND=software","--env=QT_QUICK_CONTROLS_STYLE=Fusion","--env=WAPITITUNE_MPRIS=0"]
    def run(exe,*args,extra=()):
        cp=subprocess.run([*base,*extra,str(build),exe,*map(str,args)],capture_output=True,text=True,timeout=90)
        if cp.returncode:raise RuntimeError(f"{exe} exit {cp.returncode}\n{cp.stdout[-1000:]}\n{cp.stderr[-3000:]}")
        return cp
    owned=itldir/"owned.itl"
    run("/app/bin/rockdock","create-itl-experimental",m,owned)
    assert owned.is_file()
    before=sha(owned)
    db=d/"catalog.sqlite";xml=d/"catalog.xml"
    run("/app/bin/rockdock","import-itl-experimental",owned,db)
    run("/app/bin/rockdock","export-xml",db,xml)
    assert len(plistlib.loads(xml.read_bytes())["Tracks"])==3
    capture=d/"capture.png"
    result=run("/app/bin/rockdock-qt",owned,extra=[
       "--env=ROCKDOCK_QT_CAPTURE_MODE=siwc-browser",f"--env=ROCKDOCK_QT_CAPTURE={capture}",f"--env=ROCKDOCK_QT_TEST_APPEND={itldir}"])
    assert "SIWC_BROWSER_LOCAL_ONLY_PASS" in result.stderr,result.stderr
    assert sha(owned)==before and all(sha(f)==v for f,v in media.items())
    print("Actual Flatpak KDE Platform CLI + Qt startup, consent/loopback/cancel, protected ITL and media PASS.")
