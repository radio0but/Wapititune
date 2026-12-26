#!/usr/bin/env python3
"""Metadata-only 40k ITL transaction A/B benchmark (no media files).
Run in isolated bwrap with private writable /tmp; use exact corresponding
optimized or debug binary paths, no network, device, user libraries.
"""
import hashlib,json,os,pathlib,resource,shutil,sqlite3,statistics,subprocess,sys,tempfile,time
if len(sys.argv)!=4:
    raise SystemExit("usage: benchmark-native-projection.py BASE_CLI CANDIDATE_CLI CONSTRUCTOR_PROBE")
base_cli,candidate_cli,ctor=(pathlib.Path(p).resolve() for p in sys.argv[1:])
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def run(label,*args):
    u=resource.getrusage(resource.RUSAGE_CHILDREN);t=time.perf_counter()
    p=subprocess.run(list(map(str,args)),capture_output=True,text=True,timeout=180)
    elapsed=time.perf_counter()-t;v=resource.getrusage(resource.RUSAGE_CHILDREN)
    if p.returncode:raise RuntimeError(f"{label}: {p.returncode} {p.stderr[-2000:]}")
    cpu=(v.ru_utime-u.ru_utime+v.ru_stime-u.ru_stime)
    print(f"{label}: wall {elapsed:.3f}s CPU {cpu:.3f}s",flush=True)
    return json.loads(p.stdout),elapsed
print("base CLI SHA",sha(base_cli),"candidate CLI SHA",sha(candidate_cli),"constructor SHA",sha(ctor),flush=True)
with tempfile.TemporaryDirectory(prefix="wapititune-native-projection-ab-") as td:
    d=pathlib.Path(td);cache=d/"cache";cache.mkdir(mode=0o700);source=d/"source.itl";owned=d/"owned.itl";spec=d/"spec.json"
    rows=[{"source_id":i,"persistent_id":f"{0xA000000000000000+i:016X}","name":f"Fictional title {i:05d}","artist":f"Artist {i%500:03d}","album":f"Album {i%5000:04d}","genre":"Rock","year":1980+i%40,"track":1+i%12,"size":1800000+i,"duration":180000+i,"location":f"file://localhost/fictional/media/track-{i}.mp3","native_path":f"/fictional/media/track-{i}.mp3","format":"mp3"} for i in range(1,40001)]
    spec.write_text(json.dumps({"name":"Synthetic 40k","management_uri":"file://localhost/fictional/management/","tracks":rows,"playlists":[{"name":"Existing A-B-A","members":[1,2,1]}]}));del rows
    generated,_=run("construct shared metadata-only 40k",ctor,spec,source)
    ids=[t["track_id"] for t in generated["tracks"]];assert len(ids)==40000;source_sha=sha(source)
    run("baseline adopt",base_cli,"itl-editable-copy",source,owned)
    original=sha(owned);mark=owned.with_name(".owned.itl.wapititune-edit-owner.json");original_mark=sha(mark)
    print(f"Identical input SHA {original}, bytes {owned.stat().st_size}",flush=True)
    members=[ids[0],ids[1],ids[0]]+ids[2:24]
    times={"baseline":[],"candidate":[]};works={}
    op=d/"edit.json"
    def edit(cli,path,label,operation):
        old=sha(path);op.write_text(json.dumps(operation))
        r,t=run(label,cli,"itl-edit-copy",path,old,op)
        assert r["tracks"]==40000 and r["sha256"]==sha(path)
        assert sha(pathlib.Path(r["backup"]))==old
        m=path.with_name(mark.name);assert json.loads(m.read_text())["sha256"]==r["sha256"] and m.stat().st_mode&0o777==0o600
        return r,t
    trials=int(os.environ.get("BENCH_TRIALS","3"));assert 1<=trials<=3
    for i in range(trials):
        pair=[("baseline",base_cli),("candidate",candidate_cli)]
        for label,cli in pair if i%2==0 else reversed(pair):
            trial=d/f"{label}-{i}";trial.mkdir();p=trial/"owned.itl"
            shutil.copyfile(owned,p);shutil.copyfile(mark,p.with_name(mark.name));p.with_name(mark.name).chmod(0o600)
            assert sha(p)==original and sha(p.with_name(mark.name))==original_mark
            r,t=edit(cli,p,f"{label} create trial {i+1}",{"op":"create_playlist","name":"New synthetic list","members":members})
            times[label].append(t)
            if i==trials-1:works[label]=(cli,p,r["playlist_pid"])
    for key,ts in times.items():print(key,"median create",round(statistics.median(ts),3),"range",round(min(ts),3),round(max(ts),3),flush=True)
    for label,(cli,p,pid) in works.items():
        if os.environ.get("BENCH_CREATE_ONLY")=="1":
            idx,_=run(label+" derived index",cli,"direct-itl",p,cache)
            with sqlite3.connect(f"file:{idx['catalog']}?mode=ro",uri=True) as c:
                assert c.execute("SELECT count(*) FROM tracks").fetchone()[0]==40000
                for name,expected in [("Existing A-B-A",[ids[0],ids[1],ids[0]]),("New synthetic list",members)]:
                    ordinal=c.execute("SELECT ordinal FROM playlists WHERE name=?",(name,)).fetchone()[0]
                    assert [int(r[0]) for r in c.execute("SELECT track_id FROM playlist_items WHERE playlist_ordinal=? ORDER BY position",(ordinal,))]==expected
            continue
        edit(cli,p,label+" rename",{"op":"rename_playlist","pid":pid,"name":"Renamed synthetic"})
        edit(cli,p,label+" reorder",{"op":"reorder_occurrences","pid":pid,"expected":members,"positions":list(reversed(range(len(members))))})
        edit(cli,p,label+" track rating",{"op":"track_metadata","ids":[ids[0]],"patch":{"Rating":90}})
        edit(cli,p,label+" artist and album",{"op":"track_metadata","ids":[ids[2]],"patch":{"Artist":"Another fictional artist","Album":"Another fictional album"}})
        idx,_=run(label+" derived index",cli,"direct-itl",p,cache)
        assert idx["native_editable"] and not idx["cache_hit"]
        warm,_=run(label+" warm reopen",cli,"direct-itl",p,cache);assert warm["cache_hit"]
        with sqlite3.connect(f"file:{idx['catalog']}?mode=ro",uri=True) as c:
            assert c.execute("SELECT count(*) FROM tracks").fetchone()[0]==40000
            for name,expected in [("Existing A-B-A",[ids[0],ids[1],ids[0]]),("Renamed synthetic",list(reversed(members)))]:
                ordinal=c.execute("SELECT ordinal FROM playlists WHERE name=?",(name,)).fetchone()[0]
                assert [int(r[0]) for r in c.execute("SELECT track_id FROM playlist_items WHERE playlist_ordinal=? ORDER BY position",(ordinal,))]==expected
            a=json.loads(c.execute("SELECT raw FROM tracks WHERE track_id=?",(str(ids[0]),)).fetchone()[0]);b=json.loads(c.execute("SELECT raw FROM tracks WHERE track_id=?",(str(ids[2]),)).fetchone()[0])
            assert a["Rating"]==90 and b["Artist"]=="Another fictional artist" and b["Album"]=="Another fictional album"
            pids={r[0] for r in c.execute("SELECT persistent_id FROM tracks")};assert pids=={f"{0xA000000000000000+i:016X}" for i in range(1,40001)}
    assert sha(source)==source_sha and sha(owned)==original and sha(mark)==original_mark
    print("Baseline/candidate exact input, prior source and ownership bytes, 40k count, old duplicate/new playlist order, backup markers PASS")
