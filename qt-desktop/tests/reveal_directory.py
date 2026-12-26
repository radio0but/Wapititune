#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Real Qt D-Bus ShowItems in an isolated private session bus with a
test-only FileManager1 receiver. Never launches the actual desktop explorer."""
import os,plistlib,subprocess,sys,tempfile,threading
from pathlib import Path
from smoke import ROOT,BIN

def inside():
    import dbus,dbus.service,dbus.mainloop.glib
    from gi.repository import GLib
    dbus.mainloop.glib.DBusGMainLoop(set_as_default=True)
    bus=dbus.SessionBus();name=dbus.service.BusName("org.freedesktop.FileManager1",bus=bus,do_not_queue=True)
    calls=[]
    class Receiver(dbus.service.Object):
        @dbus.service.method("org.freedesktop.FileManager1",in_signature="ass",out_signature="")
        def ShowItems(self,uris,startup):
            calls.append([str(u) for u in uris])
    receiver=Receiver(name,"/org/freedesktop/FileManager1")
    loop=GLib.MainLoop();thread=threading.Thread(target=loop.run,daemon=True);thread.start()
    try:
        with tempfile.TemporaryDirectory(prefix="rockdock-reveal-dbus-") as td:
            d=Path(td);folder=d/"Éléments fictifs";folder.mkdir();media=folder/"Piste #1.wav";media.write_bytes(b"sentinel, not music")
            xml=d/"test.xml";db=d/"catalog.sqlite"
            xml.write_bytes(plistlib.dumps({"Library Persistent ID":"1234567890ABCD00","Tracks":{
                "1":{"Track ID":1,"Persistent ID":"0000000000000001","Name":"Sélection fictive","Location":media.as_uri()},
                "2":{"Track ID":2,"Persistent ID":"0000000000000002","Name":"Distant refusé","Location":"file://remote.invalid/share/track.wav"}
            }}))
            cli=ROOT/"target/debug/rockdock"
            subprocess.run([str(cli),"cache-build",str(xml),str(db)],check=True,stdout=subprocess.DEVNULL)
            env=os.environ.copy()
            for k in ("DISPLAY","WAYLAND_DISPLAY","XAUTHORITY"):env.pop(k,None)
            env.update({"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion",
                "XDG_CONFIG_HOME":str(d/"config"),"HOME":str(d),"ROCKDOCK_QT_CAPTURE":str(d/"capture.png"),"ROCKDOCK_QT_CAPTURE_MODE":"reveal-directory"})
            before=media.read_bytes();before_db=db.read_bytes()
            result=subprocess.run([str(BIN),str(db)],env=env,capture_output=True,text=True,timeout=20)
            print(result.stdout,result.stderr);assert result.returncode==0,result.returncode
            assert calls==[[media.as_uri()]],calls
            assert before==media.read_bytes() and before_db==db.read_bytes()
            print("Actual Qt sent exactly one encoded local selected URI to private test FileManager1; remote reference refused, no desktop explorer launched.")
    finally:
        loop.quit();thread.join(timeout=2)
if __name__=="__main__":
    if len(sys.argv)>1 and sys.argv[1]=="--inside":inside()
    else:subprocess.run(["dbus-run-session","--",sys.executable,__file__,"--inside"],check=True,timeout=30)
