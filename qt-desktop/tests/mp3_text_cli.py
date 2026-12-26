#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual restricted physical MP3 text CLI with fabricated silent ID3 fixtures."""
import hashlib,json,os,sqlite3,subprocess,tempfile
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
CLI=Path(os.environ.get("WAPITITUNE_TEST_CLI",str(ROOT/"target/debug/rockdock")))
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def syncbytes(n):return bytes((n>>s)&127 for s in (21,14,7,0))
def syncnum(b):
    n=0
    for x in b:n=n*128+x
    return n
def frame(major,key,payload):
    return key+(len(payload).to_bytes(4,"big") if major==3 else syncbytes(len(payload)))+b"\0\0"+payload
def raw(data):
    assert data[:3]==b"ID3";major=data[3];end=10+syncnum(data[6:10]);at=10;frames=[]
    while at<end and data[at]:
        size=int.from_bytes(data[at+4:at+8],"big") if major==3 else syncnum(data[at+4:at+8])
        frames.append(data[at:at+10+size]);at+=10+size
    assert not any(data[at:end]);return major,frames,end-at,data[end:]
def fixture(path,major):
    _,_,_,tail=raw((ROOT/"tests/fixtures/synthetic-silence.mp3").read_bytes())
    frames=[frame(major,b"TIT2",b"\0Synthetic original"),frame(major,b"PRIV",b"fictional-owner\0\x01\x02"),frame(major,b"TPE1",b"\0Fictional artist"),
            frame(major,b"TXXX",b"\0Picard custom\0Preserved"),frame(major,b"TCON",b"\0Rock"),frame(major,b"TRCK",b"\x002"),frame(major,b"TYER" if major==3 else b"TDRC",b"\x001980")]
    body=b"".join(frames)+b"\0"*41
    path.write_bytes(b"ID3"+bytes([major,0,0])+syncbytes(len(body))+body+tail)
def run(args,ok=True):
    p=subprocess.run([str(CLI),*map(str,args)],capture_output=True,text=True,timeout=30)
    assert (p.returncode==0)==ok,(args,p.stdout,p.stderr)
    return p
def track(db):
    with sqlite3.connect(f"file:{db}?mode=ro",uri=True) as c:ids=[str(r[0]) for r in c.execute("SELECT track_id FROM tracks")]
    assert len(ids)==1;return ids[0]
def catalog(folder,db):
    run(["import-folder",folder,db]);return track(db)
def preview(db,id,patch,backup,ok=True):
    p=run(["mp3-file-tags-preview",db,id,patch,backup],ok)
    return json.loads(p.stdout) if ok else p.stderr
def apply(db,id,patch,backup,token,ok=True,confirm=True):
    p=run(["mp3-file-tags-apply",db,id,patch,backup,token]+(["--replace-original"] if confirm else []),ok)
    return json.loads(p.stdout) if ok else p.stderr
with tempfile.TemporaryDirectory(prefix="wapititune-mp3-text-cli-") as tmp:
    root=Path(tmp)
    for major in (3,4):
        d=root/f"v{major}";d.mkdir();music=d/"music";music.mkdir();source=music/"synthetic.mp3";fixture(source,major)
        before=source.read_bytes();db=d/"catalog.sqlite";id=catalog(music,db);db_sha=sha(db)
        fields=d/"fields.json";fields.write_text(json.dumps({"Name":"Nouveau titre fictif","Genre":"Blues","Track Number":3,"Year":2020}))
        backup=music/"original.backup";plan=preview(db,id,fields,backup)
        assert plan["format"]==f"MP3 / ID3v2.{major}" and plan["fields"]["Name"]["previous"]=="Synthetic original"
        apply(db,id,fields,backup,plan["token"],False,False)
        apply(db,id,fields,backup,"invalid-token",False)
        wrong=d/"wrong.json";wrong.write_text(json.dumps({"Track Number":"3"}));preview(db,id,wrong,backup,False)
        assert source.read_bytes()==before and not backup.exists() and sha(db)==db_sha
        result=apply(db,id,fields,backup,plan["token"])
        assert result["changed"] and result["audio_payload_verified"] and result["unrelated_tag_payloads_verified"]
        assert backup.read_bytes()==before and sha(db)==db_sha
        old=raw(before);new=raw(source.read_bytes());assert old[0]==new[0]==major and old[2:]==new[2:]
        selected={b"TIT2",b"TCON",b"TRCK",b"TYER" if major==3 else b"TDRC"}
        assert [x[:4] for x in old[1]]==[x[:4] for x in new[1]]
        assert [x for x in old[1] if x[:4] not in selected]==[x for x in new[1] if x[:4] not in selected]
        assert all(x[10]==(1 if major==3 else 3) for x in new[1] if x[:4] in selected)
        no=d/"no-backup";no=music/no.name;r=preview(db,id,fields,no)
        assert not r["changes_required"] and not apply(db,id,fields,no,r["token"])["changed"] and not no.exists()
        # Direct and imported historical ITL deny physical writing even with
        # the same valid MP3 file. Managed path is rejected in a local DB too.
        management=d/"library";management.mkdir();itl=management/"owned.itl";run(["create-itl-experimental",music,itl])
        idx=Path(json.loads(run(["direct-itl",itl,d/"cache"]).stdout)["catalog"])
        old_itl=sha(itl);preview(idx,track(idx),fields,no,False)
        imported=d/"historical.sqlite";run(["import-itl-experimental",itl,imported]);preview(imported,track(imported),fields,no,False)
        assert sha(itl)==old_itl
        denied=d/"Ajouts-ITL"/"synthetic"/"Lot";denied.mkdir(parents=True);copy=denied/"synthetic.mp3";copy.write_bytes(before)
        managed=d/"managed.sqlite";mid=catalog(denied,managed);preview(managed,mid,fields,denied/"unused",False);assert copy.read_bytes()==before
        # Common conflicting legacy metadata must not be silently rewritten.
        current=source.read_bytes()
        source.write_bytes(current+b"TAG"+b"\0"*125);preview(db,id,fields,no,False);assert source.read_bytes().endswith(b"TAG"+b"\0"*125)
        source.write_bytes(current+b"APETAGEX"+b"\0"*24);preview(db,id,fields,no,False)
        source.write_bytes(current)
    print("Actual MP3 strict CLI: both plain ID3 versions, exact backup/non-target/padding/audio, no-op, invalid token/type/confirmation and ITL/managed/secondary-tag refusal.")
