#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Experimental classic iPod copied iTunesDB inventory; no mount or device access."""
import argparse
import hashlib
import json
import os
import resource
import stat
import struct
import sys

VERSION = "0.2.3"
WHEEL_SHA256 = "a7c8ed77bc9ff58260d653e93cfb7d138d2f20ecb5c4109089a0ac983276e355"
MAX_DB = 64 * 1024 * 1024
MAX_TRACKS = 100000
MAX_PLAYLISTS = 4096
MAX_MEMBERS = 300000
MAX_OBJECTS = 1000000

class Invalid(ValueError):
    pass

def require(ok, message):
    if not ok:
        raise Invalid(message)

def read_stable(path, limit):
    fd=os.open(path,os.O_RDONLY|os.O_NOFOLLOW|os.O_NONBLOCK|os.O_CLOEXEC)
    with os.fdopen(fd,"rb") as f:
        a=os.fstat(f.fileno())
        require(stat.S_ISREG(a.st_mode) and 0<a.st_size<=limit,"Expected bounded regular copied input")
        data=f.read(limit+1)
        b=os.fstat(f.fileno())
    fingerprint=lambda x:(x.st_dev,x.st_ino,x.st_size,x.st_mtime_ns,x.st_ctime_ns)
    require(len(data)==a.st_size and fingerprint(a)==fingerprint(b)==fingerprint(os.stat(path,follow_symlinks=False)),"Input changed during read")
    return data

def u32(data, pos):
    return struct.unpack_from("<I",data,pos)[0]

def chunk(data,pos,end,magic,minimum):
    require(pos+12<=end and data[pos:pos+4]==magic,"Unexpected/truncated record")
    h,t=u32(data,pos+4),u32(data,pos+8)
    require(minimum<=h<=t<=end-pos,"Invalid record extent")
    return pos+h,pos+t

def preflight(data, string_types, url_types):
    # This is a conservative framing/count guard for the pinned upstream
    # parser, not a second semantic iPod parser. It refuses partial records
    # that the upstream parser might otherwise accept.
    h,end=chunk(data,0,len(data),b"mhbd",0x2c)
    require(end==len(data) and u32(data,0x10) in (25,48),"Unsupported or trailing iTunesDB format (only uncompressed versions 25/48)")
    count=u32(data,0x14)
    require(2<=count<=32,"Unexpected dataset count")
    selected={}
    ignored=[]
    pos=h
    for _ in range(count):
        body,nextpos=chunk(data,pos,end,b"mhsd",16)
        kind=u32(data,pos+12)
        if kind in (1,2):
            require(kind not in selected,"Duplicate primary dataset")
            selected[kind]=(pos,body,nextpos)
        else:
            require(kind in (3,4,5,8),"Unsupported ancillary dataset")
            ignored.append(kind)
        pos=nextpos
    require(pos==end and set(selected)=={1,2},"Incomplete primary datasets")
    object_count=0
    member_count=0
    def mhods(pos,end,count):
        nonlocal object_count
        require(count<=4096 and object_count+count<=MAX_OBJECTS,"Excessive metadata objects")
        object_count+=count
        for _ in range(count):
            body,nextpos=chunk(data,pos,end,b"mhod",24)
            typ=u32(data,pos+12)
            if typ in string_types:
                n=nextpos-body
                # URL objects also have legacy plain UTF-8 form; do not
                # interpret or export URLs. Bound both forms.
                require(n<=65552,"Oversized metadata text")
                plain_url=typ in url_types and not(n>=16 and u32(data,body) in (0,1,2) and u32(data,body+4)==n-16)
                if not plain_url:
                    require(n>=16 and u32(data,body) in (0,1,2),"Unsupported text header")
                    size=u32(data,body+4)
                    require(size==n-16,"Metadata string length mismatch")
                    raw=data[body+16:nextpos]
                    raw.decode("utf-8" if u32(data,body)==2 else "utf-16-le",errors="strict")
                else:
                    data[body:nextpos].decode("utf-8",errors="strict")
            if typ==50:require(nextpos-body>=14,"Malformed smart preference")
            if typ==51:require(nextpos-body>=16,"Malformed smart rules")
            pos=nextpos
        return pos
    for kind,(_,start,limit) in selected.items():
        magic=b"mhlt" if kind==1 else b"mhlp"
        require(start+12<=limit and data[start:start+4]==magic,"Invalid primary list")
        lh,n=u32(data,start+4),u32(data,start+8)
        require(12<=lh<=limit-start and n<=(MAX_TRACKS if kind==1 else MAX_PLAYLISTS),"List exceeds supported limits")
        pos=start+lh
        for _ in range(n):
            children,nextpos=chunk(data,pos,limit,b"mhit" if kind==1 else b"mhyp",0x9c if kind==1 else 0x24)
            off=mhods(children,nextpos,u32(data,pos+12))
            if kind==2:
                nm=u32(data,pos+16);member_count+=nm
                require(member_count<=MAX_MEMBERS,"Excessive playlist membership")
                for _ in range(nm):
                    cb,ce=chunk(data,off,nextpos,b"mhip",28)
                    require(mhods(cb,ce,u32(data,off+12))==ce,"Incomplete member metadata")
                    off=ce
            require(off==nextpos,"Unaccounted bytes in primary record")
            pos=nextpos
        require(pos==limit,"Primary list count mismatch")
    # Feed only validated primary bytes to the upstream parser. Ancillary
    # records are explicitly omitted, not interpreted. Local bytes never
    # written; this in-memory framing is not an installable iTunesDB.
    top=bytearray(data[:h])
    body=b"".join(data[p:e] for p,_,e in selected.values())
    struct.pack_into("<I",top,8,h+len(body));struct.pack_into("<I",top,0x14,2)
    return bytes(top)+body,ignored

def load_parser(wheel):
    # No installation, extras, automatic download, or context manager.
    path=os.path.abspath(wheel)
    require(os.path.basename(path)=="pygpod-0.2.3-py3-none-any.whl","Pinned upstream parser wheel required")
    wheel_bytes=read_stable(path,2*1024*1024)
    require(hashlib.sha256(wheel_bytes).hexdigest()==WHEEL_SHA256,"Parser wheel SHA-256 mismatch")
    # Pin the exact verified bytes in a sealed anonymous Linux file; a
    # replaced wheel path cannot race the later zipimport. No install.
    import fcntl
    fd=os.memfd_create("wapititune-classic-parser",os.MFD_CLOEXEC|os.MFD_ALLOW_SEALING)
    with os.fdopen(os.dup(fd),"wb") as f:f.write(wheel_bytes)
    fcntl.fcntl(fd,fcntl.F_ADD_SEALS,fcntl.F_SEAL_WRITE|fcntl.F_SEAL_GROW|fcntl.F_SEAL_SHRINK|fcntl.F_SEAL_SEAL)
    sys.path.insert(0,f"/proc/self/fd/{fd}")
    from pygpod.db.parser import parse_itunesdb
    from pygpod.db.constants import STRING_MHOD_TYPES, URL_MHOD_TYPES
    return parse_itunesdb,STRING_MHOD_TYPES,URL_MHOD_TYPES

def inventory(data,wheel):
    parse,strings,urls=load_parser(wheel)
    bounded,ignored=preflight(data,strings,urls)
    root=parse(bounded)
    tracks=[]
    playlists=[]
    ids=set()
    dbids=set()
    pids=set()
    def text(rec,typ):
        values=rec.get_mhods(typ)
        require(len(values)<=1,"Ambiguous duplicate metadata field")
        result=rec.get_mhod(typ) or ""
        require(isinstance(result,str) and "\0" not in result and "\ufffd" not in result,"Invalid metadata text")
        return result
    sections={s.fields["mhsd_type"]:s for s in root.children}
    require(len(root.children)==2 and all(len(s.children)==1 for s in root.children),"Incomplete parsed projection")
    for rec in sections[1].children[0].children:
        f=rec.fields
        tid=f["track_id"]; dbid=f["dbid"]
        require(tid>0 and tid not in ids and dbid>0 and dbid not in dbids,"Duplicate or missing device identity")
        ids.add(tid);dbids.add(dbid)
        row=dict(track_id=tid,device_dbid=f"{dbid:016X}",title=text(rec,1),artist=text(rec,4),album=text(rec,3),
                 genre=text(rec,5),album_artist=text(rec,22),composer=text(rec,12),comment=text(rec,8),
                 duration_ms=f["tracklen"],size=f["file_size"],rating_raw=f["rating"],play_count=f["play_count"],
                 year=f["year"],track_number=f["track_number"],disc_number=f["cd_number"],media_type=f.get("media_type"),
                 device_path_descriptive_only=text(rec,2),media_association=False)
        tracks.append(row)
    for rec in sections[2].children[0].children:
        f=rec.fields
        pid=f["playlist_id"]
        require(pid>0 and pid not in pids,"Duplicate or missing playlist identity")
        pids.add(pid)
        require(f["playlist_type"] in (0,1),"Unsupported playlist type")
        smart=bool(rec.get_mhods(50) or rec.get_mhods(51))
        podcast=bool(f.get("podcast_flag",0))
        members=[x.fields["track_id"] for x in rec.children if x.magic==b"mhip"]
        require(len(members)==f["num_mhips"],"Incomplete playlist membership")
        require(all(i in ids for i in members),"Dangling or unsupported grouped playlist membership")
        playlists.append(dict(device_playlist_id=f"{pid:016X}",name=text(rec,1),master=f["playlist_type"]==1,
                              smart=smart,podcast=podcast,ordered_track_ids=members,
                              transferable=False,rule_evaluated=False))
    require(sum(p["master"] for p in playlists)==1 and root.fields["db_id"]>0,"Expected one master playlist and device database identity")
    return dict(format="wapititune-classic-copy-inventory-v1",parser="pygpod",parser_version=VERSION,
                source_sha256=hashlib.sha256(data).hexdigest(),source_bytes=len(data),db_version=root.fields["db_version"],
                device_database_id=f'{root.fields["db_id"]:016X}',ignored_dataset_types=ignored,
                tracks=tracks,playlists=playlists,hardware_verified=False,source_write=False,media_read=False,
                device_identities_are_host_pids=False,physical_sync=False,signature_verified=False,scope="classic-local-copy-only")

def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("copy");p.add_argument("--parser-wheel",required=True)
    p.add_argument("--confirm-local-copy",action="store_true")
    args=p.parse_args()
    if not args.confirm_local_copy:p.error("Explicit copied-database confirmation required")
    if not (sys.flags.isolated and sys.flags.no_site and sys.dont_write_bytecode):
        p.error("Run with python3 -I -S -B for a controlled parser environment")
    try:
        resource.setrlimit(resource.RLIMIT_CORE,(0,0))
        resource.setrlimit(resource.RLIMIT_AS,(1024**3,1024**3))
        resource.setrlimit(resource.RLIMIT_CPU,(30,30))
        data=read_stable(args.copy,MAX_DB)
        report=inventory(data,args.parser_wheel)
        print(json.dumps(report,ensure_ascii=False,indent=2))
        return 0
    except Exception:
        # Do not expose arbitrary private metadata, paths or parser internals.
        print("Classic iTunesDB inventory refused: unsupported, malformed, oversized or changed copy/parser.",file=sys.stderr)
        return 2
if __name__=="__main__":
    raise SystemExit(main())
