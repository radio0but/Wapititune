#!/usr/bin/env python3
"""Actual FR/EN Qt startup, persistent language override, exact data preservation."""
import argparse
import hashlib
import os
from pathlib import Path
import plistlib
import subprocess
import tempfile

p=argparse.ArgumentParser(description=__doc__)
p.add_argument("--cli", type=Path, required=True)
p.add_argument("--qt", type=Path, required=True)
p.add_argument("--capture-dir", type=Path)
a=p.parse_args()
def sha(path):
    return hashlib.sha256(path.read_bytes()).hexdigest()
with tempfile.TemporaryDirectory(prefix="wapititune-i18n-gui-") as tmp:
    work=Path(tmp)
    for n in ("config","cache","data","runtime"):
        (work/n).mkdir(mode=0o700)
    # Deliberately use names identical to interface strings. They are data,
    # not translation keys. No physical media or network is needed.
    xml=work/"library.xml"
    xml.write_bytes(plistlib.dumps({"Library Persistent ID":"1234567890123456",
        "Tracks":{str(i):{"Track ID":i,"Persistent ID":f"{i:016X}","Name":name,"Artist":"Artistes","Album":"Morceaux","Kind":"MP3 audio file","Track Type":"File","Location":f"file://localhost/work/song{i}.mp3","Total Time":1000}
                  for i,name in ((1,"Bibliothèque"),(2,"Morceaux"))},
        "Playlists":[{"Name":"Bibliothèque","Playlist Persistent ID":"1111111111111111","Playlist Items":[{"Track ID":i} for i in (1,2,1)]}]}))
    # Actual binaries, separate settings, no host HOME, sound, USB, network.
    box=["bwrap","--unshare-all","--die-with-parent","--new-session","--clearenv","--ro-bind","/usr","/usr","--ro-bind","/etc","/etc","--dev","/dev","--proc","/proc","--tmpfs","/tmp"]
    for n in ("bin","sbin","lib","lib64"):
        q=Path("/")/n
        if q.is_symlink():box+=["--symlink",os.readlink(q),str(q)]
        elif q.is_dir():box+=["--ro-bind",str(q),str(q)]
    box+=["--ro-bind",str(a.cli.resolve(strict=True)),"/rockdock","--ro-bind",str(a.qt.resolve(strict=True)),"/rockdock-qt","--bind",str(work),"/work","--chdir","/work"]
    for k,v in {"HOME":"/work","PATH":"/usr/bin:/bin","XDG_CONFIG_HOME":"/work/config","XDG_CACHE_HOME":"/work/cache","XDG_DATA_HOME":"/work/data","XDG_RUNTIME_DIR":"/work/runtime","QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion"}.items():box+=["--setenv",k,v]
    subprocess.run(box+["/bin/sh","-c","test ! -e /home && test ! -e /dev/snd && test ! -e /dev/bus/usb && test ! -e /run/user"],check=True)
    subprocess.run(box+["/rockdock","cache-build","/work/library.xml","/work/catalog.sqlite"],check=True,timeout=40)
    source=sha(xml);catalog=sha(work/"catalog.sqlite")
    cases=[("fr_CA.UTF-8","i18n-fr","system-fr"),("en_US.UTF-8","i18n-en-save-fr","system-en"),("en_US.UTF-8","i18n-fr-save-system","forced-fr"),("en_US.UTF-8","i18n-en","system-en-restored")]
    for locale,mode,label in cases:
        capture=work/(label+".png")
        r=subprocess.run(box+["--setenv","LANG",locale,"--setenv","ROCKDOCK_QT_CAPTURE_MODE",mode,"--setenv","ROCKDOCK_QT_CAPTURE","/work/"+capture.name,"/rockdock-qt","/work/catalog.sqlite"],capture_output=True,text=True,timeout=40)
        print(label,r.returncode,r.stdout,r.stderr)
        assert r.returncode==0 and "I18N_OK" in r.stdout+r.stderr,(label,r.returncode)
        assert capture.stat().st_size>5000
        assert sha(xml)==source and sha(work/"catalog.sqlite")==catalog
        if a.capture_dir:
            a.capture_dir.mkdir(parents=True,exist_ok=True)
            with (a.capture_dir/capture.name).open("xb") as f:f.write(capture.read_bytes())
    print("I18N_GUI_OK FR/EN system locale, preference override/restart/restore, unmodified XML, catalog, playlist names and duplicate order.")
