#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Actual restricted physical FLAC text CLI, synthetic media only."""
import hashlib,json,os,sqlite3,struct,subprocess,tempfile
from pathlib import Path
ROOT=Path(__file__).resolve().parents[2]
CLI=Path(os.environ.get("WAPITITUNE_TEST_CLI",str(ROOT/"target/debug/rockdock")))
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def raw_flac(data):
    assert data[:4]==b"fLaC";at=4;blocks=[]
    while True:
        kind=data[at];n=int.from_bytes(data[at+1:at+4],"big");at+=4
        blocks.append((kind&127,data[at:at+n]));at+=n
        if kind&128:return blocks,data[at:]
def encode_flac(blocks,tail):
    return b"fLaC"+b"".join(bytes([k|(128 if i+1==len(blocks) else 0)])+len(p).to_bytes(3,"big")+p for i,(k,p) in enumerate(blocks))+tail
def encode_comments(vendor,entries):
    return struct.pack("<I",len(vendor))+vendor+struct.pack("<I",len(entries))+b"".join(struct.pack("<I",len(e))+e for e in entries)
def decode_comments(raw):
    at=0
    def take_int():
        nonlocal at
        n=struct.unpack_from("<I",raw,at)[0];at+=4;return n
    def take(n):
        nonlocal at
        out=raw[at:at+n];at+=n;return out
    vendor=take(take_int());entries=[take(take_int()) for _ in range(take_int())]
    assert at==len(raw);return vendor,entries
def fixture(path):
    blocks,tail=raw_flac((ROOT/"tests/fixtures/synthetic-silence.flac").read_bytes())
    vendor=b"Fictional original vendor";entries=[b"TiTlE=Fictional before",b"ARTIST=Fictional artist",b"ALBUM=Fictional album",b"ALBUMARTIST=Fictional ensemble",b"GENRE=Rock",b"TRACKNUMBER=2",b"TRACKTOTAL=12",b"DATE=1980",b"COMMENT=Unrelated comment",b"X-CUSTOM=first",b"x-custom=second"]
    indexes=[i for i,(k,_) in enumerate(blocks) if k==4];assert len(indexes)==1
    blocks[indexes[0]]=(4,encode_comments(vendor,entries));blocks.insert(1,(2,b"TESTsynthetic application block"))
    path.write_bytes(encode_flac(blocks,tail));return vendor,entries
def run(args,ok=True):
    p=subprocess.run([str(CLI),*map(str,args)],capture_output=True,text=True,timeout=35)
    if ok:assert p.returncode==0,(args,p.stdout,p.stderr)
    else:assert p.returncode!=0,(args,p.stdout,p.stderr)
    return p
def track_id(db):
    with sqlite3.connect(f"file:{db}?mode=ro",uri=True) as conn:
        ids=[str(row[0]) for row in conn.execute("SELECT track_id FROM tracks")]
    assert len(ids)==1;return ids[0]
def make_catalog(source,dest):
    run(["import-folder",source,dest]);return track_id(dest)
def preview(db,id,patch,backup,ok=True):
    p=run(["flac-file-tags-preview",db,id,patch,backup],ok)
    return json.loads(p.stdout) if ok else p.stderr
def apply(db,id,patch,backup,token,ok=True,confirm=True):
    p=run(["flac-file-tags-apply",db,id,patch,backup,token]+(["--replace-original"] if confirm else []),ok)
    return json.loads(p.stdout) if ok else p.stderr
with tempfile.TemporaryDirectory(prefix="wapititune-flac-cli-") as t:
    d=Path(t);music=d/"music";music.mkdir();source=music/"synthetic.flac";vendor,entries=fixture(source)
    original=source.read_bytes();db=d/"local.sqlite";id=make_catalog(music,db);catalog_sha=sha(db)
    patch=d/"patch.json";patch.write_text(json.dumps({"Name":"Titre fictif","Genre":"Blues","Track Number":3,"Year":2020}))
    backup=music/"original.backup"
    plan=preview(db,id,patch,backup);assert plan["source"]==str(source) and plan["backup"]==str(backup) and plan["fields"]["Name"]["previous"]=="Fictional before"
    assert plan["source_sha256"]==sha(source)
    apply(db,id,patch,backup,plan["token"],False,False)
    apply(db,id,patch,backup,"stale-token",False)
    wrong=d/"wrong.json";wrong.write_text(json.dumps({"Track Number":"3"}))
    preview(db,id,wrong,backup,False)
    assert source.read_bytes()==original and not backup.exists() and sha(db)==catalog_sha
    result=apply(db,id,patch,backup,plan["token"])
    assert result["changed"] and result["audio_payload_verified"] and result["unrelated_tag_payloads_verified"]
    assert sha(db)==catalog_sha and backup.read_bytes()==original and sha(source)==result["source_sha256_after"]
    before,tail=raw_flac(original);after,newtail=raw_flac(source.read_bytes())
    assert tail==newtail and hashlib.sha256(tail).hexdigest()==plan["media_tail_sha256"]
    assert [b for b in before if b[0]!=4]==[b for b in after if b[0]!=4]
    v,actual=decode_comments(next(b for k,b in after if k==4))
    expected=entries.copy();expected[0]=b"TiTlE=Titre fictif";expected[4]=b"GENRE=Blues";expected[5]=b"TRACKNUMBER=3";expected[7]=b"DATE=2020"
    assert v==vendor and actual==expected
    second=music/"unused.backup";nochange=preview(db,id,patch,second)
    assert not nochange["changes_required"] and not apply(db,id,patch,second,nochange["token"])["changed"] and not second.exists()
    # Historical/owned direct indexes both refused, independent local catalogue intact.
    management=d/"management";management.mkdir();native=management/"Wapititune Library.itl"
    run(["create-itl-experimental",music,native])
    native_before=sha(native);index=json.loads(run(["direct-itl",native,d/"cache"]).stdout)["catalog"]
    preview(Path(index),track_id(Path(index)),patch,second,False)
    imported=d/"historical.sqlite";run(["import-itl-experimental",native,imported])
    preview(imported,track_id(imported),patch,second,False)
    assert sha(native)==native_before and sha(db)==catalog_sha
    managed=d/"Ajouts-ITL"/"synthetic"/"Lot";managed.mkdir(parents=True)
    file=managed/"synthetic.flac";file.write_bytes(original);shared=d/"managed.sqlite";mid=make_catalog(managed,shared)
    preview(shared,mid,patch,managed/"unused.backup",False);assert file.read_bytes()==original
    wrong_dir=d/"mp3";wrong_dir.mkdir();mp3=wrong_dir/"synthetic.mp3";mp3.write_bytes((ROOT/"tests/fixtures/synthetic-silence.mp3").read_bytes());mp3db=d/"mp3.sqlite";mpid=make_catalog(wrong_dir,mp3db)
    preview(mp3db,mpid,patch,wrong_dir/"unused.backup",False)
    print("Actual FLAC CLI: exact backup, unchanged local DB/vendor/unrelated comments+blocks+audio tail; invalid token/confirmation/type, direct/historical/managed/MP3 denied.")
