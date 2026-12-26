#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Smoke a private bundle using a copied ITL, in an isolated no-media/no-network
namespace. Never use the sole original ITL. No real device, playback or pairing."""
import argparse
import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import time

def sha(path):return hashlib.sha256(path.read_bytes()).hexdigest()
def main():
    parser=argparse.ArgumentParser(description=__doc__)
    parser.add_argument('bundle',type=Path)
    parser.add_argument('fixture',type=Path,help='Previously authorized copied ITL only')
    parser.add_argument('--expected-tracks',type=int,required=True)
    parser.add_argument('--synthetic-repeat',action='store_true',help='Also assert a fabricated A-B-A playlist in direct mode')
    parser.add_argument('--capture',type=Path,help='Optional new PNG path; may reveal copied metadata')
    args=parser.parse_args()
    bundle=args.bundle.resolve(strict=True);fixture=args.fixture.resolve(strict=True)
    if not fixture.is_file() or fixture.stat().st_size>128*1024*1024:raise RuntimeError('Expected bounded ITL fixture')
    if args.capture and args.capture.exists():raise RuntimeError('Capture path exists')
    if not shutil.which('bwrap'):raise RuntimeError('bubblewrap required; no fallback exposing media paths')
    subprocess.run(['sha256sum','--quiet','-c','SHA256SUMS'],cwd=bundle,check=True)
    before=sha(fixture)
    with tempfile.TemporaryDirectory(prefix='rockdock-release-smoke-') as td:
        work=Path(td);copy=work/'fixture.itl';shutil.copyfile(fixture,copy)
        assert sha(copy)==before
        for directory in ('runtime','cache','config'):
            (work/directory).mkdir(mode=0o700)
        copy.chmod(0o400)
        # Only the application bundle, system runtime and one metadata fixture
        # are visible; /home, mounted media, physical USB, network and desktop
        # session are deliberately not bound.
        box=['bwrap','--unshare-net','--unshare-pid','--die-with-parent','--new-session',
            '--clearenv','--ro-bind','/usr','/usr','--ro-bind','/etc','/etc','--dev','/dev',
            '--proc','/proc','--tmpfs','/tmp']
        for name in ('bin','lib','lib64','sbin'):
            p=Path('/')/name
            if p.is_symlink():box+=['--symlink',os.readlink(p),str(p)]
            elif p.is_dir():box+=['--ro-bind',str(p),str(p)]
        box+=['--ro-bind',str(bundle),'/bundle','--bind',str(work),'/work','--ro-bind',str(copy),'/work/fixture.itl','--chdir','/work',
            '--setenv','HOME','/work','--setenv','PATH','/usr/bin:/bin','--setenv','LANG','C.UTF-8',
            '--setenv','XDG_CONFIG_HOME','/work/config','--setenv','XDG_CACHE_HOME','/work/cache',
            '--setenv','XDG_RUNTIME_DIR','/work/runtime','--setenv','QT_QPA_PLATFORM','offscreen',
            '--setenv','QT_QUICK_BACKEND','software','--setenv','QT_QUICK_CONTROLS_STYLE','Fusion']
        # An explicit filesystem/USB gate, before invoking the application.
        subprocess.run(box+['/bin/sh','-c','test ! -e /home && test ! -e /dev/bus/usb && test ! -e /run/user'],check=True,timeout=10)
        start=time.monotonic()
        result=subprocess.run(box+['/bundle/bin/rockdock','direct-itl','/work/fixture.itl','/work/cli-cache'],
            check=True,capture_output=True,text=True,timeout=30)
        report=json.loads(result.stdout);duration=time.monotonic()-start
        assert report['read_only'],report
        page=json.loads(subprocess.check_output(box+['/bundle/bin/rockdock','cache-page',report['catalog']],text=True,timeout=10))
        assert page['library_count']==args.expected_tracks,(page['library_count'],args.expected_tracks)
        index=work/'cli-cache'/Path(report['catalog']).name
        assert index.stat().st_mode & 0o777 == 0o400
        catalog_hash=sha(index)
        start=time.monotonic()
        launcher='/bundle/Wapititune' if (bundle/'Wapititune').is_file() else '/bundle/RockDock'
        mode='direct-itl' if args.synthetic_repeat else 'direct-itl-real'
        result=subprocess.run(box+['--setenv','ROCKDOCK_QT_CAPTURE','/work/capture.png','--setenv','ROCKDOCK_QT_CAPTURE_MODE',mode,launcher,'/work/fixture.itl'],
            capture_output=True,text=True,check=True,timeout=30)
        launch_capture=time.monotonic()-start
        if (work/'capture.png').stat().st_size<5000:raise RuntimeError('Native Qt render unavailable')
        assert sha(index)==catalog_hash,'Catalog changed during read-only launch'
        gui_indices=list((work/'cache').rglob('*.sqlite'))
        assert gui_indices and all(p.stat().st_mode & 0o777 == 0o400 for p in gui_indices)
        assert sha(copy)==before and sha(fixture)==before,'Source ITL changed'
        assert not (work/'media').exists()
        if args.capture:
            with args.capture.open('xb') as f:f.write((work/'capture.png').read_bytes())
        print(f'Actual isolated native Qt launch: {page["library_count"]} tracks; import with namespace setup {duration:.3f}s; GUI launch + test capture timer {launch_capture:.3f}s.')
        print('ITL and catalog hashes unchanged; no home, physical USB, desktop or network mounted.')
if __name__=='__main__':main()
