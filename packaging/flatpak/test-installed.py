#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Test two real remote proposals on an isolated Flatpak installation.
Only synthetic silence and temporary metadata are used. The host CLI contacts
the newly created app-specific Unix socket, not any other user's sessions.
"""
import argparse, hashlib, json, os, pathlib, plistlib, subprocess, sys, tempfile, time
ROOT=pathlib.Path(__file__).resolve().parents[2]
sys.path.insert(0,str(ROOT/"qt-desktop/tests"))
from smoke import fixture
p=argparse.ArgumentParser(description=__doc__)
p.add_argument("candidate",type=pathlib.Path)
p.add_argument("--branch",default="master")
a=p.parse_args()
stage=a.candidate.resolve()
assert (stage/"isolated-install").is_dir()
APP="io.github.radio0but.Wapititune"
env=os.environ|{"FLATPAK_USER_DIR":str(stage/"isolated-install"),"FLATPAK_SYSTEM_DIR":str(pathlib.Path.home()/".local/share/flatpak")}
app_runtime=pathlib.Path(os.environ["XDG_RUNTIME_DIR"])/"app"/APP
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def until(f,seconds=60):
    end=time.monotonic()+seconds
    while time.monotonic()<end:
        v=f()
        if v:return v
        time.sleep(.1)
    raise RuntimeError("Timed out")
with tempfile.TemporaryDirectory(prefix="wapititune-device-qt-smoke-") as td:
    d=pathlib.Path(td).resolve()
    (d/"synthetic-fixture.marker").write_text("Wapititune synthetic silence test only\n")
    m=d/"source";m.mkdir();target=d/"ai-target";target.mkdir()
    for i,(n,title) in enumerate((("a.wav","A first"),("b.wav","B second"),("c.wav","C third")),1):
        fixture(m/n,title,"Synthetic","Silent album",2001,i)
    for n in ("config","cache","data"):(d/n).mkdir(mode=0o700)
    media={f:sha(f) for f in m.iterdir()}
    base=["flatpak","run","--user","--unshare=network","--unshare=ipc","--nofilesystem=host:reset",
          "--nofilesystem=xdg-music","--nofilesystem=/run/media","--nofilesystem=/media","--nofilesystem=/mnt",
          f"--filesystem={d}","--nosocket=wayland","--nosocket=x11","--nosocket=pulseaudio","--nodevice=dri",
          f"--env=HOME={d}",f"--env=XDG_CONFIG_HOME={d/'config'}",f"--env=XDG_CACHE_HOME={d/'cache'}",f"--env=XDG_DATA_HOME={d/'data'}",
          "--env=QT_QPA_PLATFORM=offscreen","--env=QT_QUICK_BACKEND=software","--env=QT_QUICK_CONTROLS_STYLE=Fusion","--env=WAPITITUNE_MPRIS=0"]
    ref=f"{APP}//{a.branch}"
    # Flatpak deliberately forces its XDG directories after command-line
    # env options. Set synthetic paths inside the sandbox process instead.
    wrapper='export HOME="$1" XDG_CONFIG_HOME="$1/config" XDG_CACHE_HOME="$1/cache" XDG_DATA_HOME="$1/data" TMPDIR=/tmp; shift; exec "$@"'
    def launch(exe,*args,extra=()):
        return [*base,*extra,"--command=sh",ref,"-c",wrapper,"sh",str(d),exe,*map(str,args)]
    def cmd(*args):
        r=subprocess.run(launch("/app/bin/rockdock",*args),env=env,capture_output=True,text=True,timeout=90)
        assert r.returncode==0,(r.stdout,r.stderr)
        return r
    def local(op,lease,payload=None,ok=True):
        r=subprocess.run(["python3",str(ROOT/"scripts/wapititune-assistant.py"),op,str(lease)],input=json.dumps(payload) if payload is not None else None,capture_output=True,text=True,timeout=8)
        assert (r.returncode==0)==ok,(op,r.stderr)
        return json.loads(r.stdout) if ok else None
    owned=target/"owned.itl";cmd("create-itl-experimental",m,owned)
    baseline=sha(owned)
    marker=owned.with_name(".owned.itl.wapititune-edit-owner.json");marker_before=sha(marker)
    old=set(app_runtime.glob("wapiti-r-*")) if app_runtime.is_dir() else set()
    log=d/"qt.log"
    extra=["--env=ROCKDOCK_QT_CAPTURE_MODE=remote-assistant",f"--env=ROCKDOCK_QT_CAPTURE={d/'capture.png'}",
           f"--env=ROCKDOCK_QT_TEST_APPEND={target}",'--env=ROCKDOCK_QT_FOLDER_CHOICE={"remote":"queue-live"}']
    with log.open("w") as f:
        proc=subprocess.Popen(launch("/app/bin/rockdock-qt",owned,extra=extra),env=env,stdout=f,stderr=f)
    try:
        def ready():
            if proc.poll() is not None:raise RuntimeError(log.read_text())
            if "REMOTE_LEASE_READY" not in log.read_text():return None
            new=set(app_runtime.glob("wapiti-r-*"))-old
            assert len(new)==1,new
            return next(iter(new))
        lease=until(ready)
        def deposit(name,order):
            begin=local("remote-begin",lease,{"prompt":"Fictitious "+name,"confirmed":True})
            assert begin["deferred"] and begin["status"]=="search"
            found=local("search",lease,{"field":"artist","match":"exact","value":"Synthetic","limit":100})
            ids={r["title"]:r["id"] for r in found["tracks"]}
            prop={"session":begin["session"],"name":name,"tracks":[ids[t] for t in order]}
            assert local("propose",lease,prop)["status"]=="pending_remote_review"
            return begin["session"]
        a1=deposit("Queue first",["C third","A first","C third"])
        s=until(lambda:(r if (r:=local("remote-status",lease))["status"]=="queued" else None))
        assert s["receipt"]["name"]=="Queue first" and not s["nonce"]
        local("remote-confirm",lease,{"session":a1,"review_hash":"0"*64,"nonce":"0"*48,"confirmed":True},ok=False)
        assert sha(owned)==baseline and sha(marker)==marker_before
        assert deposit("Queue second",["B second","A first"])!=a1
        assert proc.wait(timeout=60)==0,log.read_text()
        assert "REMOTE_QUEUE_LIVE_APPROVED" in log.read_text(),log.read_text()
        assert not lease.exists()
    finally:
        if proc.poll() is None:proc.terminate();proc.wait(timeout=15)
    after=d/"after.sqlite";xml=d/"after.xml";cmd("import-itl-experimental",owned,after);cmd("export-xml",after,xml)
    data=plistlib.loads(xml.read_bytes())
    ids={v["Name"]:v["Track ID"] for v in data["Tracks"].values()}
    lists={p["Name"]:p for p in data["Playlists"]}
    assert [i["Track ID"] for i in lists["Queue first"]["Playlist Items"]]==[ids["C third"],ids["A first"],ids["C third"]]
    assert [i["Track ID"] for i in lists["Queue second"]["Playlist Items"]]==[ids["B second"],ids["A first"]]
    assert all(sha(f)==v for f,v in media.items())
    print("Installed Flatpak: host-to-sandbox Dot bridge, one deferred proposal per prompt, local approval, ordered ITL playlists and unchanged assets PASS")
