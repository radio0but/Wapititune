#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Integrated migration acceptance on explicitly authorized COPIES of the
genuine ITL/XML pair and exported playlist. Private Bubblewrap, no audio/media
mounts, desktop session, USB, network, companion app or automatic sync."""
import argparse,hashlib,json,os,plistlib,shutil,subprocess,tempfile
from pathlib import Path
ROOT=Path(__file__).resolve().parents[1]
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def memberships(lib):
    return {p["Playlist Persistent ID"]:(p["Name"],p.get("Parent Persistent ID"),bool(p.get("Folder")),tuple(i["Track ID"] for i in p.get("Playlist Items",[]))) for p in lib["Playlists"]}
def playlist_signature(xml):
    return [xml["Tracks"][str(i["Track ID"])]["Persistent ID"] for i in xml["Playlists"][0]["Playlist Items"]]
def main():
    p=argparse.ArgumentParser(description=__doc__)
    p.add_argument("itl_copy",type=Path);p.add_argument("xml_copy",type=Path);p.add_argument("list_copy",type=Path)
    p.add_argument("--expected-tracks",type=int,required=True)
    p.add_argument("--bundle",type=Path,help="Test the exact private bundle and its real launcher instead of debug binaries")
    p.add_argument("--older-bundle",type=Path,help="Optional older bundle to verify schema-2 refusal after local removal")
    p.add_argument("--capture",type=Path,help="Optional new private screenshot from the real native launcher")
    a=p.parse_args()
    if a.older_bundle and not a.bundle:raise RuntimeError("Older-bundle comparison requires --bundle")
    if a.capture and a.capture.exists():raise RuntimeError("Capture destination exists")
    inputs=[a.itl_copy.resolve(strict=True),a.xml_copy.resolve(strict=True),a.list_copy.resolve(strict=True)]
    for source in inputs:
        if not source.is_file() or source.stat().st_size>128*1024*1024:raise RuntimeError("Use bounded authorized copies")
    hashes=[sha(p) for p in inputs]
    if a.bundle:
        bundle=a.bundle.resolve(strict=True)
        subprocess.run(["sha256sum","--quiet","-c","SHA256SUMS"],cwd=bundle,check=True)
        cli_cmd="/opt/rockdock/bin/rockdock";qt_cmd="/opt/rockdock/RockDock"
        app_mount=["--ro-bind",str(bundle),"/opt/rockdock"]
    else:
        cli=(ROOT/"target/debug/rockdock").resolve(strict=True);qt=(ROOT/"qt-desktop/target/debug/rockdock-qt").resolve(strict=True)
        cli_cmd="/rockdock";qt_cmd="/rockdock-qt";app_mount=["--ro-bind",str(cli),cli_cmd,"--ro-bind",str(qt),qt_cmd]
    if a.older_bundle:
        older=a.older_bundle.resolve(strict=True)
        subprocess.run(["sha256sum","--quiet","-c","SHA256SUMS"],cwd=older,check=True)
        app_mount += ["--ro-bind",str(older/"bin/rockdock"),"/old-rockdock"]
    with tempfile.TemporaryDirectory(prefix="rockdock-family-migration-") as td:
        work=Path(td);(work/"runtime").mkdir(mode=0o700)
        names=["copy.itl","copy.xml","playlist.xml"]
        for src,name in zip(inputs,names):shutil.copyfile(src,work/name)
        pair_xml=plistlib.loads((work/"copy.xml").read_bytes())
        playlist_xml=plistlib.loads((work/"playlist.xml").read_bytes())
        box=["bwrap","--unshare-net","--unshare-pid","--die-with-parent","--new-session","--clearenv",
             "--ro-bind","/usr","/usr","--ro-bind","/etc","/etc","--dev","/dev","--proc","/proc","--tmpfs","/tmp"]
        for name in ("bin","sbin","lib","lib64"):
            q=Path("/")/name
            if q.is_symlink():box+=["--symlink",os.readlink(q),str(q)]
            elif q.is_dir():box+=["--ro-bind",str(q),str(q)]
        box+=app_mount+["--bind",str(work),"/work","--chdir","/work",
            "--setenv","HOME","/work","--setenv","PATH","/usr/bin:/bin","--setenv","XDG_CONFIG_HOME","/work/config",
            "--setenv","XDG_CACHE_HOME","/work/cache","--setenv","XDG_RUNTIME_DIR","/work/runtime",
            "--setenv","QT_QPA_PLATFORM","offscreen","--setenv","QT_QUICK_BACKEND","software","--setenv","QT_QUICK_CONTROLS_STYLE","Fusion"]
        subprocess.run(box+["/bin/sh","-c","test ! -e /home && test ! -e /dev/bus/usb && test ! -e /run/user"],check=True)
        def cmd(*args,ok=True):
            r=subprocess.run(box+[cli_cmd,*args],capture_output=True,text=True,timeout=30)
            if ok and r.returncode!=0:raise RuntimeError(r.stderr)
            return r
        comparison=json.loads(cmd("compare-itl-xml","/work/copy.itl","/work/copy.xml").stdout)
        assert comparison["track_identity_candidate"] and comparison["playlist_identity_order_candidate"]
        assert comparison["tracks"]["shared_track_ids"]==a.expected_tracks
        assert not comparison["physical_device_compatibility_verified"] and not comparison["sync_authorized"]
        assert comparison["itl_copy_sha256"]==hashes[0] and comparison["xml_copy_sha256"]==hashes[1]
        # Use XML as metadata/date authority after candidate ID comparison.
        cmd("cache-build","/work/copy.xml","/work/collection.sqlite")
        catalog=work/"collection.sqlite";before=sha(catalog)
        cmd("export-xml","/work/collection.sqlite","/work/export-initial.xml")
        exported=plistlib.loads((work/"export-initial.xml").read_bytes())
        assert exported["Tracks"]==pair_xml["Tracks"],"Track metadata changed in authoritative XML import/export"
        assert memberships(exported)==memberships(pair_xml),"Original playlist hierarchy/order mismatch"
        assert len(exported["Tracks"])==a.expected_tracks
        assert sha(catalog)==before
        # Deliberately absent roots, no media files are available inside box.
        rules=work/"rules.json";rules.write_text("[]")
        p0=json.loads(cmd("preview-locations","/work/collection.sqlite","/work/rules.json").stdout)
        rules.write_text(json.dumps([{"source":g,"destination":f"/work/not-present-{i}"} for i,g in enumerate(p0["groups"])]))
        review=json.loads(cmd("preview-locations","/work/collection.sqlite","/work/rules.json").stdout)
        assert review["eligible"]==0 and not review["can_apply"]
        assert cmd("apply-locations","/work/collection.sqlite","/work/rules.json",review["token"],ok=False).returncode!=0
        assert sha(catalog)==before
        # The previously exported standalone real playlist is imported by exact
        # library/track identity. No duplicate track records or audio copies.
        playlist_review=json.loads(cmd("preview-playlist-import","/work/collection.sqlite","/work/playlist.xml").stdout)
        assert playlist_review["eligible"] and playlist_review["matching"]==3 and playlist_review["duplicate_names"]==0
        imported=json.loads(cmd("apply-playlist-import","/work/collection.sqlite","/work/playlist.xml",playlist_review["review_token"]).stdout)
        ordinal=str(imported["ordinal"]);assert imported["local_only"]
        cmd("export-playlist","/work/collection.sqlite",ordinal,"/work/playlist-reexport.xml")
        reexport=plistlib.loads((work/"playlist-reexport.xml").read_bytes())
        assert playlist_signature(reexport)==playlist_signature(playlist_xml)
        sig=playlist_signature(reexport);assert len(sig)==3 and sig[0]==sig[2] and sig[0]!=sig[1]
        after=sha(catalog)
        replay=json.loads(cmd("preview-playlist-import","/work/collection.sqlite","/work/playlist.xml").stdout)
        assert str(replay["replay_ordinal"])==ordinal
        assert json.loads(cmd("apply-playlist-import","/work/collection.sqlite","/work/playlist.xml",replay["review_token"]).stdout)["ordinal"]==imported["ordinal"]
        assert sha(catalog)==after
        cmd("export-xml","/work/collection.sqlite","/work/export-final.xml")
        final=plistlib.loads((work/"export-final.xml").read_bytes())
        assert final["Tracks"]==pair_xml["Tracks"] and len(final["Tracks"])==a.expected_tracks
        assert all(memberships(final).get(k)==v for k,v in memberships(pair_xml).items())
        assert len(final["Playlists"])==len(pair_xml["Playlists"])+1
        if a.bundle:
            dup=json.loads(cmd("review-library","/work/collection.sqlite","duplicates","/work/duplicates.json").stdout)
            loc=json.loads(cmd("review-library","/work/collection.sqlite","locations").stdout)
            assert dup["checked_tracks"]==a.expected_tracks and loc["checked_tracks"]==a.expected_tracks and not dup["read_media"] and not loc["read_media"]
            assert sha(catalog)==after and (work/"duplicates.json").stat().st_mode&0o777==0o600
            # Use only the copied local derived catalog. Hide one repeated
            # playlist title then restore. The older executable must refuse
            # schema 2 rather than silently exposing hidden songs.
            track=str(reexport["Playlists"][0]["Playlist Items"][0]["Track ID"])
            removal=json.loads(cmd("preview-track-removal","/work/collection.sqlite",track).stdout)
            assert removal["count"]==1
            assert json.loads(cmd("apply-track-removal","/work/collection.sqlite",removal["token"],track).stdout)["removed"]==1
            cmd("export-playlist","/work/collection.sqlite",ordinal,"/work/visible-playlist.xml")
            visible=plistlib.loads((work/"visible-playlist.xml").read_bytes());assert len(playlist_signature(visible))==1 and playlist_signature(visible)[0]==sig[1]
            if a.older_bundle:
                old=subprocess.run(box+["/old-rockdock","cache-page","/work/collection.sqlite"],capture_output=True,text=True,timeout=20)
                assert old.returncode!=0 and "Unsupported RockDock catalog" in old.stderr
            last=json.loads(cmd("last-track-removal","/work/collection.sqlite").stdout)
            assert json.loads(cmd("undo-track-removal","/work/collection.sqlite",last["batch"]).stdout)["restored"]==1
            cmd("export-xml","/work/collection.sqlite","/work/after-undo.xml")
            restored=plistlib.loads((work/"after-undo.xml").read_bytes())
            assert restored["Tracks"]==final["Tracks"] and memberships(restored)==memberships(final)
            after=sha(catalog)
            print("Exact bundle diagnostics, local A/B/A removal+undo and restored full metadata verified; older schema refusal:",bool(a.older_bundle))
        # Actual native Qt app opens the local resulting catalog without play
        # or device discovery; the only visible volume is metadata lab.
        actual=subprocess.run(box+["--setenv","ROCKDOCK_QT_CAPTURE","/work/qt.png",qt_cmd,"/work/collection.sqlite"],
            capture_output=True,text=True,check=True,timeout=20)
        assert (work/"qt.png").stat().st_size>5000 and sha(catalog)==after
        if a.capture:
            with a.capture.open("xb") as out:out.write((work/"qt.png").read_bytes())
        assert [sha(p) for p in inputs]==hashes
        assert [sha(work/name) for name in names]==hashes
        print(f'Integrated real ITL/XML: {a.expected_tracks} matching track IDs/PIDs, {comparison["playlists"]["matched_by_pid"]} matching playlist identities/order, dates diagnostic {comparison["date_added_itl_minus_xml_seconds"]}; XML export all metadata exactly preserved.')
        print(f'Missing-location apply blocked; standalone three occurrences A/B/A remapped by PID, replay idempotent, {a.expected_tracks} tracks retained; native Qt render successful; all source copies byte-identical.')
        print('No audio/media mounts, USB, desktop, network, device pairing or autoplay. Private metadata outputs removed with lab.')
if __name__=="__main__":main()
