#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Real Qt diagnostic tabs, selection and read-only report on fake tracks."""
import os, json, plistlib, sqlite3, subprocess, sys, tempfile
from pathlib import Path
from smoke import ROOT, BIN

def main():
    out=Path(sys.argv[1]).resolve() if len(sys.argv)>1 else None
    with tempfile.TemporaryDirectory(prefix='rockdock-triage-qt-') as tmp:
        d=Path(tmp);xml=d/'fictif.xml';catalog=d/'copy.sqlite';file=d/'local sentinel.mp3';file.write_bytes(b'not audio, sentinel')
        tracks={str(i):{"Track ID":i,"Persistent ID":pid,"Name":name,"Artist":"Fictif","Album":"Version "+str(i),"Total Time":ms,"Location":path} for i,pid,name,ms,path in (
          (1,'AAAAAAAAAAAAAAAA','Même titre',10000,file.as_uri()),(2,'aaaaaaaaaaaaaaaa','Même titre',11000,'file://localhost'+file.as_uri()[7:]),
          (3,'0000000000000003','Autre version',30000,'C:/Music/old.mp3'),(4,'0000000000000004','Absent',30000,(d/'missing.mp3').as_uri()),
          (5,'0000000000000005','URI distante',30000,'https://example.invalid/not-opened'),(6,'0000000000000006','Sans emplacement',30000,''))}
        xml.write_bytes(plistlib.dumps({"Library Persistent ID":"1234567890ABCDEF","Tracks":tracks,"Playlists":[]}));src=xml.read_bytes();sentinel=file.read_bytes()
        cli=ROOT/'target/debug/rockdock';subprocess.run([str(cli),'cache-build',str(xml),str(catalog)],check=True,stdout=subprocess.DEVNULL);before=catalog.read_bytes()
        for mode in ('triage-duplicate','triage-missing','triage-missing-small','triage-small','triage-filter','triage-select','triage-export'):
            cap=(out or d)/(mode+'.png');assert not cap.exists();report=d/'diagnostic.json';env=os.environ|{"QT_QPA_PLATFORM":"offscreen","QT_QUICK_BACKEND":"software","QT_QUICK_CONTROLS_STYLE":"Fusion","XDG_CONFIG_HOME":str(d/'config'),"ROCKDOCK_QT_CAPTURE_MODE":mode,"ROCKDOCK_QT_CAPTURE":str(cap),"ROCKDOCK_QT_TEST_EXPORT":str(report)}
            result=subprocess.run([str(BIN),str(catalog)],env=env,capture_output=True,text=True,timeout=30);print(mode,result.stdout,result.stderr);assert result.returncode==0,(mode,result.returncode);assert cap.stat().st_size>5000
            assert catalog.read_bytes()==before and xml.read_bytes()==src and file.read_bytes()==sentinel
            if mode=='triage-export':
                obj=json.loads(report.read_text());assert len(obj['categories']['same_pid'])==2;assert report.stat().st_mode&0o777==0o600
        print('Qt native tabs and row checks, selected removal fresh review without commit, path audit and private report: zero changes to source, catalog or sentinel.')
if __name__=='__main__':main()
