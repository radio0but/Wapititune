#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Offscreen metadata/cover workflow: original silent audio, owned ITL only."""
import hashlib,json,os,subprocess,tempfile,shutil,struct,zlib,sys,plistlib
from pathlib import Path
from smoke import ROOT,BIN,fixture

def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def cmd(*args):return subprocess.run([str(ROOT/'target/debug/rockdock'),*map(str,args)],check=True,capture_output=True,text=True)
def png(p):
 def chunk(t,d):return struct.pack('!I',len(d))+t+d+struct.pack('!I',zlib.crc32(t+d)&0xffffffff)
 w=h=320;pixels=b''.join(b'\0'+b''.join(bytes((x%256,y%256,160)) for x in range(w)) for y in range(h));p.write_bytes(b'\x89PNG\r\n\x1a\n'+chunk(b'IHDR',struct.pack('!IIBBBBB',w,h,8,2,0,0,0))+chunk(b'IDAT',zlib.compress(pixels))+chunk(b'IEND',b''))
with tempfile.TemporaryDirectory(prefix='wapititune-device-qt-smoke-') as td:
 d=Path(td).resolve();(d/'synthetic-fixture.marker').write_text('Wapititune synthetic silence test only\n');target=d/'metadata-target';target.mkdir();music=d/'source';music.mkdir();audio=music/'track.wav';fixture(audio,'Fictional title','Fictional artist','Fictional original',1978,1);audioSha=sha(audio);cover=d/'cover.png';png(cover);coverSha=sha(cover)
 db=d/'catalog.sqlite';xml=d/'fixture.xml';xml.write_bytes(plistlib.dumps({'Library Persistent ID':'1234567890123456','Tracks':{'1':{'Track ID':1,'Persistent ID':'1111111111111111','Name':'Fictional title','Artist':'Fictional artist','Album':'Fictional original','Location':audio.as_uri(),'Total Time':3000,'Kind':'WAV audio file'}},'Playlists':[]}));cmd('cache-build',xml,db)
 owned=target/'owned.itl';cmd('create-itl-experimental',music,owned);original=sha(owned);marker=target/'.owned.itl.wapititune-edit-owner.json';marker_before=sha(marker)
 config=d/'config';cache=d/'cache';runtime=d/'runtime';runtime.mkdir(mode=0o700);cache.mkdir(mode=0o700)
 env={k:v for k,v in os.environ.items() if not k.startswith('ROCKDOCK_QT_')};env.update({'HOME':str(d),'XDG_CONFIG_HOME':str(config),'XDG_CACHE_HOME':str(cache),'XDG_RUNTIME_DIR':str(runtime),'LANG':'fr_CA.UTF-8','LC_ALL':'fr_CA.UTF-8','QT_QPA_PLATFORM':'offscreen','QT_QUICK_BACKEND':'software','QT_QUICK_CONTROLS_STYLE':'Fusion','ROCKDOCK_QT_TEST_APPEND':str(target),'ROCKDOCK_QT_TEST_COVER':str(cover)})
 out=Path(sys.argv[1]) if len(sys.argv)>1 else None
 if out:out.mkdir(parents=True,exist_ok=True)
 def run(mode,source,config_override=None):
  shot=d/(mode+'.png');e=env|{'ROCKDOCK_QT_CAPTURE_MODE':mode,'ROCKDOCK_QT_CAPTURE':str(shot)}
  if config_override:e['XDG_CONFIG_HOME']=str(config_override)
  result=subprocess.run([str(BIN),str(source)],env=e,capture_output=True,text=True,timeout=100);print(result.stdout,result.stderr);assert result.returncode==0,(mode,result.returncode)
  assert shot.stat().st_size>5000
  if out:shutil.copy2(shot,out/shot.name)
  return result
 run('metadata-artwork-owned',owned);assert sha(owned)==original and sha(marker)==marker_before
 registry=config/'rockdock/native-artwork';assert registry.is_dir() and registry.stat().st_mode&0o777==0o700;blobs=list(registry.rglob('*.cover'));links=list(registry.rglob('*.link'));assert len(blobs)==len(links)==1 and sha(blobs[0])==coverSha and links[0].stat().st_mode&0o777==0o600
 # Change native text via the approved native writer; paper-thin artwork link must persist across derived-index regeneration.
 after=d/'owned.sqlite';cmd('import-itl-experimental',owned,after);final=d/'owned.xml';cmd('export-xml',after,final);track=next(iter(plistlib.loads(final.read_bytes())['Tracks'].values()))['Track ID'];edit=d/'edit.json';edit.write_text(json.dumps({'op':'track_metadata','ids':[track],'patch':{'Comments':'Test native metadata'}}));cmd('itl-edit-copy',owned,sha(owned),edit);changed=sha(owned);assert changed!=original
 run('metadata-artwork-reopen',owned);assert sha(owned)==changed and not list(registry.rglob('*.link'))
 historical=target/'historical.itl';shutil.copyfile(owned,historical);hist=sha(historical);run('metadata-artwork-readonly',historical);assert sha(historical)==hist
 run('metadata-layout-small',db)
 run('metadata-release-picker',db)
 assert sha(audio)==audioSha and sha(cover)==coverSha
 print('METADATA_WORKFLOW_OK: native cover persists across ITL revision, historical gate, compact/footer, reviewed edition, media intact.')
