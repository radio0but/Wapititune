#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual Qt menu recovery smoke; optional private KWin Wayland protocol test.
Never registers anything on the real desktop's session bus. Uses fictional XML,
a private home, runtime directory and compositor, and no physical audio/device.
The Wayland test requires kwin_wayland, dbus-python and PyGObject; it simulates
the registrar and consumer, not a real installed panel widget.
"""
import argparse
import contextlib
import os
import re
from pathlib import Path
import subprocess
import sys
import tempfile
import time
from smoke import ROOT, BIN
BIN=Path(os.environ.get("WAPITITUNE_QT_TEST_BINARY",str(BIN)))

def registrar():
    import dbus, dbus.service, dbus.mainloop.glib
    from gi.repository import GLib
    dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
    bus = dbus.SessionBus()
    name = dbus.service.BusName("com.canonical.AppMenu.Registrar", bus=bus)
    consumer = dbus.service.BusName("org.kde.kappmenuview", bus=bus)
    class Registrar(dbus.service.Object):
        @dbus.service.method("com.canonical.AppMenu.Registrar", in_signature="uo", out_signature="")
        def RegisterWindow(self, window, path): pass
        @dbus.service.method("com.canonical.AppMenu.Registrar", in_signature="u", out_signature="")
        def UnregisterWindow(self, window): pass
    obj = Registrar(name, "/com/canonical/AppMenu/Registrar")
    print("READY", flush=True)
    GLib.MainLoop().run()

@contextlib.contextmanager
def child(args, env, log):
    with log.open("w") as out:
        p = subprocess.Popen(args, env=env, stdout=out, stderr=subprocess.STDOUT)
        try:
            yield p
        finally:
            if p.poll() is None:
                p.terminate()
                try: p.wait(timeout=5)
                except subprocess.TimeoutExpired: p.kill(); p.wait()

def env_for(d):
    e = os.environ.copy()
    for k in ["DISPLAY", "WAYLAND_DISPLAY", "XAUTHORITY", "SESSION_MANAGER"]:
        e.pop(k, None)
    for k, name in [("HOME", "home"),("XDG_CONFIG_HOME", "config"),
                    ("XDG_DATA_HOME", "data"),("XDG_CACHE_HOME", "cache"),
                    ("XDG_STATE_HOME", "state"),("XDG_RUNTIME_DIR", "runtime")]:
        p=d/name;p.mkdir(mode=0o700);e[k]=str(p)
    return e | {"QT_QUICK_BACKEND":"software","LIBGL_ALWAYS_SOFTWARE":"1",
        "ROCKDOCK_QT_TEST_SOURCE":str(ROOT/"tests/fixtures"),
        "ROCKDOCK_QT_TEST_XML":str(ROOT/"tests/fixtures/native.xml"),
        "PIPEWIRE_REMOTE":"rockdock-test-no-physical-audio",
        "PULSE_SERVER":"unix:"+str(d/"unavailable-pulse"),
        "QT_NO_XDG_DESKTOP_PORTAL":"1"}

def smoke(d,e,mode):
    capture=d/(mode+".png")
    runenv=e|{"ROCKDOCK_QT_TEST_DEST":str(d/(mode+".sqlite")),
              "ROCKDOCK_QT_CAPTURE":str(capture),"ROCKDOCK_QT_CAPTURE_MODE":mode}
    p=subprocess.run([str(BIN)],env=runenv,capture_output=True,text=True,timeout=22)
    assert p.returncode==0,(mode,p.returncode,p.stdout,p.stderr)
    assert capture.stat().st_size>5000
    print(mode,"OK")
    return capture

def verify_native_layout(pid,address=None):
    import dbus
    bus=dbus.SessionBus()
    service=bus.get_object("org.freedesktop.DBus","/org/freedesktop/DBus")
    daemon=dbus.Interface(service,"org.freedesktop.DBus")
    names=[n for n in daemon.ListNames() if n.startswith(":")]
    if address is not None:
        name,path=address
        assert int(daemon.GetConnectionUnixProcessID(name))==pid,(name,pid)
    else:
        name=next(n for n in names if int(daemon.GetConnectionUnixProcessID(n))==pid)
        path="/MenuBar/1"
    iface=dbus.Interface(bus.get_object(name,path),"com.canonical.dbusmenu")
    def labels():
        _,tree=iface.GetLayout(0,-1,["label","type","enabled","toggle-state"])
        result={}
        def walk(row):
            id,props,children=row
            if "label" in props:result[str(props["label"])]=(id,dict(props))
            for c in children:walk(c)
        walk(tree)
        assert len(tree[2])==7 and len(result)>40
        return result
    items=labels()
    assert any("Préférences" in x for x in items)
    auto=next(x for x in items if "Menus automatiques" in x)
    local=next(x for x in items if "Barre de menus" in x)
    assert int(items[auto][1]["toggle-state"])==1
    assert int(items[local][1]["toggle-state"])==0
    iface.Event(items[local][0],"clicked",dbus.Int32(0,variant_level=1),dbus.UInt32(0))
    time.sleep(.5);items=labels()
    assert int(items[local][1]["toggle-state"])==1 and int(items[auto][1]["toggle-state"])==0
    iface.Event(items[auto][0],"clicked",dbus.Int32(0,variant_level=1),dbus.UInt32(0))
    time.sleep(.5);items=labels()
    assert int(items[local][1]["toggle-state"])==0 and int(items[auto][1]["toggle-state"])==1
    print("Actual D-Bus layout and action callbacks OK:",len(items),"labels")

def menu_export(log,offset=0):
    # Use the actual compositor-advertised D-Bus path after the Loader is
    # destroyed/recreated, never assume its object number stays at 1.
    text=log.read_text(errors="replace")[offset:]
    addresses=re.findall(r'\.set_address\("([^"]*)",\s*"([^"]*)"\)',text)
    live=[(name,path) for name,path in addresses if name and path.startswith("/MenuBar/")]
    return live[-1] if live else None

def wait_menu_export(app,log,offset=0):
    for _ in range(60):
        assert app.poll() is None,log.read_text()
        address=menu_export(log,offset)
        if address:
            time.sleep(.5)
            return address
        time.sleep(.15)
    raise RuntimeError("No fresh native menu export after consumer appeared: "+log.read_text()[-5000:])

def private_reconnect(d,e,bus):
    log=d/"reconnect.log";regargs=[sys.executable,__file__,"--registrar"]
    with child(regargs,e,d/"registrar-first.log") as first:
        for _ in range(50):
            if bus.name_has_owner("com.canonical.AppMenu.Registrar"):break
            time.sleep(.1)
        else:raise RuntimeError("Initial registrar unavailable")
        with child([str(BIN)],e|{"ROCKDOCK_QT_TEST_DEST":str(d/"reconnect.sqlite"),"WAYLAND_DEBUG":"client"},log) as app:
            address=wait_menu_export(app,log)
            verify_native_layout(app.pid,address)
            first.terminate();first.wait(timeout=5)
            # Two polling intervals ensure the Qt bridge observed actual
            # consumer loss before the replacement registrar appears.
            time.sleep(4.5)
            assert not bus.name_has_owner("com.canonical.AppMenu.Registrar")
            assert not bus.name_has_owner("org.kde.kappmenuview")
            assert app.poll() is None
            offset=len(log.read_text(errors="replace"))
            with child(regargs,e,d/"registrar-second.log") as second:
                for _ in range(50):
                    if bus.name_has_owner("com.canonical.AppMenu.Registrar"):break
                    time.sleep(.1)
                else:raise RuntimeError("Replacement registrar unavailable")
                renewed=wait_menu_export(app,log,offset)
                verify_native_layout(app.pid,renewed)
                print("Same running app recovered native menu after consumer reconnection:",address[1],"->",renewed[1])
    print("Private KWin/D-Bus consumer reconnection verified; no real desktop involved.")

def private_test(wayland,reconnect=False):
    with tempfile.TemporaryDirectory(prefix="rockdock-menu-") as temp:
        d=Path(temp);e=env_for(d)
        if not reconnect:
            smoke(d,e|{"QT_QPA_PLATFORM":"offscreen"},"global-menu-fallback")
            smoke(d,e|{"QT_QPA_PLATFORM":"offscreen"},"global-menu-hidden")
        if not wayland and not reconnect:return
        import dbus
        bus=dbus.SessionBus()
        sock="rockdock-menu-test"
        with child(["kwin_wayland","--virtual","--socket",sock,"--width","1100","--height","725",
                    "--no-lockscreen","--no-global-shortcuts","--no-kactivities"],e,d/"kwin.log") as compositor:
            for _ in range(60):
                if (Path(e["XDG_RUNTIME_DIR"])/sock).exists():break
                assert compositor.poll() is None,(d/"kwin.log").read_text()
                time.sleep(.15)
            else:raise RuntimeError("Private KWin socket missing")
            e|={"QT_QPA_PLATFORM":"wayland","WAYLAND_DISPLAY":sock,"QT_QPA_PLATFORMTHEME":"kde"}
            if reconnect:
                private_reconnect(d,e,bus)
                return
            with child([sys.executable,__file__,"--registrar"],e,d/"registrar.log") as reg:
                for _ in range(30):
                    if bus.name_has_owner("com.canonical.AppMenu.Registrar"):break
                    time.sleep(.1)
                else:raise RuntimeError("Private registrar never appeared")
                with child([str(BIN)],e|{"ROCKDOCK_QT_TEST_DEST":str(d/"native.sqlite"),"WAYLAND_DEBUG":"client"},d/"native.log") as app:
                    time.sleep(4)
                    assert app.poll() is None,(d/"native.log").read_text()
                    verify_native_layout(app.pid)
                    assert ".set_address(" in (d/"native.log").read_text()
                smoke(d,e,"global-menu-native")
                mode="global-menu-loss";capture=d/(mode+".png")
                with child([str(BIN)],e|{"ROCKDOCK_QT_TEST_DEST":str(d/(mode+".sqlite")),
                        "ROCKDOCK_QT_CAPTURE":str(capture),"ROCKDOCK_QT_CAPTURE_MODE":mode},d/"loss.log") as app:
                    time.sleep(5)
                    assert app.poll() is None,(d/"loss.log").read_text()
                    reg.terminate();reg.wait(timeout=5)
                    assert app.wait(timeout=15)==0,(d/"loss.log").read_text()
                    assert capture.stat().st_size>5000
                    print(mode,"OK")
        print("Global menu verified against the isolated simulated consumer and actual KWin Wayland protocol.")

if __name__=="__main__":
    p=argparse.ArgumentParser()
    p.add_argument("--wayland",action="store_true")
    p.add_argument("--reconnect",action="store_true",help="Private KWin same-process registrar loss and return (no other smokes)")
    p.add_argument("--private-bus",action="store_true",help=argparse.SUPPRESS)
    p.add_argument("--registrar",action="store_true",help=argparse.SUPPRESS)
    a=p.parse_args()
    if a.registrar:registrar()
    elif a.private_bus:private_test(a.wayland,a.reconnect)
    else:
        subprocess.run(["dbus-run-session","--",sys.executable,__file__,"--private-bus"]+
                       (["--wayland"] if a.wayland else [])+(["--reconnect"] if a.reconnect else []),check=True)
