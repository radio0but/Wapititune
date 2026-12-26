#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Synthetic upstream-generated standalone databases; no device or media."""
import hashlib,json,os,pathlib,struct,subprocess,sys,tempfile

ROOT=pathlib.Path(__file__).resolve().parents[1]
HELPER=ROOT/'scripts/inspect-classic-itunesdb.py'
WHEEL=pathlib.Path(sys.argv[1]).resolve()
assert hashlib.sha256(WHEEL.read_bytes()).hexdigest()=="a7c8ed77bc9ff58260d653e93cfb7d138d2f20ecb5c4109089a0ac983276e355"
sys.path.insert(0,str(WHEEL))
from pygpod.db.parser import Record,parse_itunesdb
from pygpod.db.writer import make_string_mhod,write_itunesdb
from pygpod.device.mountpoint import _build_empty_itunesdb

def record(magic,size,vals):
    r=Record(magic,size,size);h=bytearray(size)
    h[:4]=magic;struct.pack_into("<II",h,4,size,size)
    for offset,fmt,value in vals:struct.pack_into(fmt,h,offset,value)
    r.raw_header=bytes(h)
    return r

def fixture(version,duplicate=False,dangling=False):
    root=parse_itunesdb(_build_empty_itunesdb("Fictif"))
    h=bytearray(root.raw_header);struct.pack_into("<I",h,16,version);root.raw_header=bytes(h)
    bytype={s.fields["mhsd_type"]:s.children[0] for s in root.children}
    for i in (10,11):
        t=record(b"mhit",584,[(16,"<I",10 if duplicate else i),(31,"<B",80),
                            (36,"<I",12345),(40,"<I",32000),(0x70,"<Q",0xA000000000000000+i)])
        t.children=[make_string_mhod(1,"Fictif é "+str(i)),make_string_mhod(4,"Artiste"),make_string_mhod(3,"Album"),
                    make_string_mhod(2,":iPod_Control:Music:F00:fictional"+str(i)+".mp3")]
        bytype[1].children.append(t)
    def member(i):
        return record(b"mhip",76,[(24,"<I",i)])
    # Include the same two tracks in the type-2 master, plus a repeated
    # ordinary playlist. Type-3 podcast mirror is intentionally separate.
    bytype[2].children[0].children.extend([member(10),member(11)])
    pl=record(b"mhyp",108,[(20,"<B",0),(28,"<Q",0xB000000000000001)])
    pl.children=[make_string_mhod(1,"Trajet")]+[member(i) for i in (10,999 if dangling else 11,10)]
    bytype[2].children.append(pl)
    return write_itunesdb(root)

with tempfile.TemporaryDirectory(prefix="wapititune-classic-synthetic-") as tmp:
    d=pathlib.Path(tmp);src=d/"iTunesDB"
    def run(data,ok=True,confirm=True,parser=WHEEL):
        src.write_bytes(data)
        args=[sys.executable,"-I","-S","-B",str(HELPER),str(src),"--parser-wheel",str(parser)]
        if confirm:args.append("--confirm-local-copy")
        p=subprocess.run(args,capture_output=True,text=True,timeout=20)
        assert src.read_bytes()==data
        if not ok:
            assert p.returncode!=0 and not p.stdout,(p.returncode,p.stdout,p.stderr);return
        assert p.returncode==0,(p.returncode,p.stderr)
        report=json.loads(p.stdout)
        assert report["source_sha256"]==hashlib.sha256(data).hexdigest()
        assert report["hardware_verified"] is report["source_write"] is report["media_read"] is report["physical_sync"] is False
        assert report["device_identities_are_host_pids"] is False
        assert [t["track_id"] for t in report["tracks"]]==[10,11]
        assert [t["device_dbid"] for t in report["tracks"]]==["A00000000000000A","A00000000000000B"]
        assert report["tracks"][0]["title"]=="Fictif é 10"
        assert all(t["media_association"] is False and "Location" not in t for t in report["tracks"])
        assert next(p["ordered_track_ids"] for p in report["playlists"] if p["name"]=="Trajet")==[10,11,10]
        assert report["ignored_dataset_types"]==[3]
    a=fixture(25);run(a);run(fixture(48))
    run(a,ok=False,confirm=False)
    run(fixture(25,duplicate=True),ok=False)
    run(fixture(25,dangling=True),ok=False)
    run(a[:-1],ok=False);run(a+b"x",ok=False)
    changed=bytearray(a);struct.pack_into("<I",changed,16,99);run(bytes(changed),ok=False)
    changed=bytearray(a);struct.pack_into("<I",changed,20,99);run(bytes(changed),ok=False)
    run(b"SQLite format 3\0"+bytes(128),ok=False)
    run(b"hdfm"+bytes(128),ok=False)
    wrong=d/WHEEL.name;wrong.write_bytes(b"invalid wheel");run(a,ok=False,parser=wrong)
    # Refuse even an explicitly named symlink or oversized sparse file.
    link=d/"symlink-iTunesDB";link.symlink_to(src)
    huge=d/"huge-iTunesDB"
    with huge.open("wb") as f:f.truncate(64*1024*1024+1)
    for suspect in (link,huge):
        result=subprocess.run([sys.executable,"-I","-S","-B",str(HELPER),str(suspect),"--parser-wheel",str(WHEEL),"--confirm-local-copy"],capture_output=True,text=True,timeout=20)
        assert result.returncode!=0 and not result.stdout
    print("Classic copied iTunesDB: synthetic versions 25/48, ordered duplicate occurrences, strict framing/identity/hash/consent refusals PASS")
