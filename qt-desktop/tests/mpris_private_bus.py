#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Private-session MPRIS tests, never on a real desktop bus/device.
Run under bwrap with private /tmp and /run/user, /dev without audio/USB,
no network and dbus-run-session. Mode 'bridge' compiles the tiny independent
probe; mode 'app' uses the already built Qt and CLI with a guarded silent
catalog fixture. No Qt app compilation here.
"""
import hashlib,json,os,pathlib,re,signal,subprocess,sys,tempfile,time,wave
from smoke import ROOT,BIN
mode=sys.argv[1] if len(sys.argv)>1 else "bridge"
assert mode in ("bridge","app")
addr=os.environ.get("DBUS_SESSION_BUS_ADDRESS","")
assert addr.startswith("unix:path=/tmp/"),"Private temporary Unix session bus required"
service="org.mpris.MediaPlayer2.Wapititune";path="/org/mpris/MediaPlayer2"
player="org.mpris.MediaPlayer2.Player";root="org.mpris.MediaPlayer2";props="org.freedesktop.DBus.Properties"
def call(method,*args,ok=True):
    r=subprocess.run(["gdbus","call","--session","--dest",service,"--object-path",path,"--method",method,*map(str,args)],capture_output=True,text=True,timeout=3)
    assert (r.returncode==0)==ok,(method,r.stdout,r.stderr)
    return r.stdout.strip()
def get(k):return call(props+".Get",player,k)
def waitfor(k,text):
    for _ in range(70):
        if text in get(k):return
        time.sleep(.05)
    raise AssertionError((k,text,get(k)))
def position():return int(re.search(r"int64 (\d+)",get("Position")).group(1))
def track():return re.search(r"objectpath '([^']+)'",get("Metadata")).group(1)
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
with tempfile.TemporaryDirectory(prefix="wapititune-device-qt-smoke-") as td:
    d=pathlib.Path(td).resolve();runtime=d/"runtime";runtime.mkdir(mode=0o700)
    media=d/"source";media.mkdir()
    for n in ["a","b"]:
        with wave.open(str(media/f"{n}.wav"),"wb") as w:w.setnchannels(2);w.setsampwidth(2);w.setframerate(8000);w.writeframes(b"\0"*(8000*4*8))
    hashes={p:sha(p) for p in media.iterdir()}
    env={k:v for k,v in os.environ.items() if not k.startswith("ROCKDOCK_QT_")}
    env.update({"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","XDG_RUNTIME_DIR":str(runtime),"XDG_CONFIG_HOME":str(d/"config"),"XDG_CACHE_HOME":str(d/"cache"),"HOME":td})
    if mode=="bridge":
        probe=d/"bridge";flags=subprocess.check_output(["pkg-config","--cflags","--libs","Qt6Core","Qt6Gui","Qt6Quick","Qt6Qml","Qt6DBus"],text=True).split()
        subprocess.run(["g++","-std=c++17","-O1","-fPIC","-o",str(probe),str(pathlib.Path(__file__).resolve().with_name("mpris_bridge_probe.cpp")),*flags],check=True)
        argv=[str(probe),str(pathlib.Path(__file__).resolve().with_name("mpris_bridge_fixture.qml")),str(media)]
        first,second="Fictional A","Fictional B"
    else:
        # Existing app catalog + safe explicit one-shot load request. Initial
        # remote Play must not create a current track or auto-select anything.
        catalog=d/"catalog.sqlite";subprocess.run([str(ROOT/"target/debug/rockdock"),"import-folder",str(media),str(catalog)],check=True,capture_output=True)
        catalog_hash=sha(catalog)
        target=d/"mpris-target";target.mkdir()
        (d/"synthetic-fixture.marker").write_text("Wapititune synthetic silence test only\n")
        env.update({"ROCKDOCK_QT_CAPTURE_MODE":"mpris-smoke","ROCKDOCK_QT_CAPTURE":str(d/"capture.png"),"ROCKDOCK_QT_TEST_APPEND":str(target),"WAPITITUNE_MPRIS_TEST_BUS":addr})
        argv=[str(BIN),str(catalog)]
        first,second="a","b"
    p=subprocess.Popen(argv,env=env,stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
    mon=None
    try:
        for _ in range(60):
            ready=subprocess.run(["gdbus","call","--session","--dest",service,"--object-path",path,"--method",props+".Get",root,"Identity"],capture_output=True)
            if ready.returncode==0:break
            if p.poll() is not None:raise RuntimeError(p.communicate())
            time.sleep(.1)
        print("MPRIS root",call(props+".GetAll",root));waitfor("PlaybackStatus","'Stopped'")
        if mode=="app":
            waitfor("CanPlay","false")
            call(player+".Play");time.sleep(.2);waitfor("PlaybackStatus","'Stopped'")
            assert "mpris:trackid" not in get("Metadata")
            (target/"load-request").write_text("Load synthetic track\n")
            waitfor("PlaybackStatus","'Playing'");waitfor("Metadata",f"xesam:title': <'{first}'")
        a=track();assert str(d) not in get("Metadata")
        mon=subprocess.Popen(["gdbus","monitor","--session","--dest",service,"--object-path",path],stdout=subprocess.PIPE,stderr=subprocess.PIPE,text=True)
        call(player+".Play");waitfor("PlaybackStatus","'Playing'");time.sleep(.25);assert position()>0
        call(player+".Pause");waitfor("PlaybackStatus","'Paused'");k=position();time.sleep(.25);assert abs(position()-k)<100000
        call(player+".Next");waitfor("PlaybackStatus","'Paused'");waitfor("Metadata",f"xesam:title': <'{second}'")
        b=track();assert a!=b
        waitfor("CanSeek","true");before=position()
        call(player+".SetPosition",a,"1000000");time.sleep(.1);assert abs(position()-before)<100000
        call(player+".SetPosition",b,"500000");time.sleep(.3);assert abs(position()-500000)<100000,position()
        call(player+".Stop");waitfor("PlaybackStatus","'Stopped'")
        call(player+".Previous");waitfor("Metadata",f"xesam:title': <'{first}'");waitfor("PlaybackStatus","'Stopped'")
        call(props+".Set",player,"Volume","<0.4>");assert "0.4" in get("Volume")
        call(props+".Set",player,"Shuffle","<true>");assert "true" in get("Shuffle")
        call(props+".Set",player,"LoopStatus","<'Track'>");assert "Track" in get("LoopStatus")
        call(player+".OpenUri","https://example.invalid/not-opened",ok=False)
        call(player+".Play");waitfor("PlaybackStatus","'Playing'");call(player+".Play");waitfor("PlaybackStatus","'Playing'")
        call(player+".PlayPause");waitfor("PlaybackStatus","'Paused'")
        time.sleep(.3);mon.terminate();out,_=mon.communicate(timeout=5);mon=None
        assert "PropertiesChanged" in out and "Seeked" in out and "'Position':" not in out
        assert all(sha(p)==s for p,s in hashes.items())
        if mode=="app":assert sha(catalog)==catalog_hash
        print(mode,"private session-bus MPRIS staged silence controls, paused/stopped navigation, stale seek, signals, URI refusal, unchanged files PASS")
    finally:
        if mon:mon.terminate();mon.communicate(timeout=5)
        p.terminate();out,err=p.communicate(timeout=5);print(out,err)
        # Connection-owned name must disappear on exit.
        r=subprocess.run(["gdbus","call","--session","--dest","org.freedesktop.DBus","--object-path","/org/freedesktop/DBus","--method","org.freedesktop.DBus.NameHasOwner",service],capture_output=True,text=True)
        assert "false" in r.stdout
