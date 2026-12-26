#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Real copied legacy ITL regression, with no media/home/device/network inside
namespace. A deliberately absent destination must NEVER be treated as matched."""
import argparse,hashlib,json,os,shutil,subprocess,tempfile
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument('itl_copy',type=Path);p.add_argument('--expected-tracks',type=int,required=True)
    args=p.parse_args();source=args.itl_copy.resolve(strict=True);cli=(ROOT/'target/debug/rockdock').resolve(strict=True)
    if source.stat().st_size>128*1024*1024:raise RuntimeError('Use a bounded authorized ITL copy')
    original=sha(source)
    with tempfile.TemporaryDirectory(prefix='rockdock-legacy-location-') as td:
        d=Path(td);copy=d/'copy.itl';shutil.copyfile(source,copy)
        rules=d/'rules.json';rules.write_text('[]')
        box=['bwrap','--unshare-net','--unshare-pid','--die-with-parent','--new-session','--clearenv',
            '--ro-bind','/usr','/usr','--ro-bind','/etc','/etc','--dev','/dev','--proc','/proc','--tmpfs','/tmp']
        for name in ('bin','sbin','lib','lib64'):
            q=Path('/')/name
            if q.is_symlink():box+=['--symlink',os.readlink(q),str(q)]
            elif q.is_dir():box+=['--ro-bind',str(q),str(q)]
        box+=['--ro-bind',str(cli),'/rockdock','--bind',str(d),'/work','--chdir','/work','--setenv','HOME','/work','--setenv','PATH','/usr/bin:/bin']
        subprocess.run(box+['/bin/sh','-c','test ! -e /home && test ! -e /dev/bus/usb && test ! -e /run/user'],check=True)
        def cmd(*items):return subprocess.run(box+['/rockdock',*items],capture_output=True,text=True,timeout=30)
        imported=cmd('import-itl-experimental','/work/copy.itl','/work/catalog.sqlite')
        assert imported.returncode==0,imported.stderr
        db=d/'catalog.sqlite';baseline=sha(db)
        empty=cmd('preview-locations','/work/catalog.sqlite','/work/rules.json');assert empty.returncode==0,empty.stderr
        p0=json.loads(empty.stdout);assert p0["track_count"]==args.expected_tracks
        groups=p0['groups'];rules.write_text(json.dumps([{"source":group,"destination":f"/work/absent-volume-{i}"} for i,group in enumerate(groups)]))
        reviewed=cmd('preview-locations','/work/catalog.sqlite','/work/rules.json');assert reviewed.returncode==0,reviewed.stderr
        p1=json.loads(reviewed.stdout);assert p1["eligible"]==0 and not p1["can_apply"] and not p1["read_media"]
        assert p1["counts"].get("mapped_missing",0)==sum(groups.values()),p1["counts"]
        apply=cmd('apply-locations','/work/catalog.sqlite','/work/rules.json',p1['token'])
        assert apply.returncode!=0 and sha(db)==baseline and sha(copy)==original
        report=cmd('export-location-report','/work/catalog.sqlite','/work/rules.json',p1['token'],'/work/location-report.json')
        assert report.returncode==0,report.stderr
        complete=json.loads((d/'location-report.json').read_text())
        assert len(complete["rows"])==args.expected_tracks and sha(db)==baseline
        assert sha(source)==original
        print('Actual copied ITL:',args.expected_tracks,'tracks; source groups:',groups,'; empty review:',p0['counts'],'; mapped-to-absent-dir review:',p1['counts'])
        print('Apply blocked; original ITL/copy/catalog SHA256 unchanged; complete private report generated only inside lab; no media accessible.')
if __name__=='__main__':main()
