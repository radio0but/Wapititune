#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Real offscreen Qt device controls with disposable original silence.

Usage: python3 qt-desktop/tests/device_folder_cd.py [android|portable|cd|all] [capture-directory]
No physical device is touched. The CD mock path is explicitly guarded
inside the Rust bridge, and aborts if the temp fixture marker is missing.
"""
import hashlib
import json
import os
import plistlib
from pathlib import Path
import shutil
import subprocess
import sys
import tempfile
import wave

from smoke import ROOT, BIN, fixture


def digest(path):
    h = hashlib.sha256()
    with path.open("rb") as stream:
        while chunk := stream.read(256 * 1024):
            h.update(chunk)
    return h.hexdigest()


def synthetic_catalog(root):
    music = root / "source"
    music.mkdir()
    files = [music / name for name in ("1.wav", "2.wav", "3.wav")]
    # A deliberately larger, entirely silent PCM fixture lets the UI's
    # immediate cancel button interrupt a real in-progress SHA256 preview.
    with wave.open(str(files[0]), "wb") as out:
        out.setnchannels(1)
        out.setsampwidth(2)
        out.setframerate(8000)
        for _ in range(32):
            out.writeframesraw(b"\0" * (1024 * 1024))
    fixture(files[1], "B second", "Synthetic", "Silent lab", 2001, 2)
    fixture(files[2], "C third", "Synthetic", "Silent lab", 2001, 3)
    track_dict = {
        str(i): {
            "Track ID": i,
            "Persistent ID": f"{i:016X}",
            "Name": title,
            "Artist": "Synthetic",
            "Album": "Silent lab",
            "Kind": "WAV audio file",
            "Location": f.as_uri(),
            "Total Time": 3000,
            "Size": f.stat().st_size,
        }
        for i, (title, f) in enumerate(zip(("A first", "B second", "C third"), files), 1)
    }
    xml = root / "library.xml"
    xml.write_bytes(plistlib.dumps({
        "Library Persistent ID": "1122334455667788",
        "Tracks": track_dict,
        "Playlists": [{
            "Name": "Synthetic A B A",
            "Playlist Persistent ID": "0000000000000A01",
            "Playlist Items": [{"Track ID": 1}, {"Track ID": 2}, {"Track ID": 1}],
        }, {
            "Name": "Music",
            "Master": True,
            "Playlist Persistent ID": "0000000000000A02",
            "Playlist Items": [{"Track ID": i} for i in (1, 2, 3)],
        }],
    }))
    catalog = root / "catalog.sqlite"
    subprocess.run([str(ROOT / "target/debug/rockdock"), "cache-build", str(xml), str(catalog)],
                   check=True, stdout=subprocess.DEVNULL)
    return catalog, files


def verify_android(target, files):
    managed = target / "Wapititune Sync"
    manifest = json.loads((managed / ".wapititune-manifest.json").read_text())
    paths = manifest["entries"]
    tracks = {entry["id"]: name for name, entry in paths.items() if entry["kind"] == "track"}
    assert set(tracks) == {"1", "3"}, tracks
    for track, name in tracks.items():
        assert digest(managed / name) == digest(files[int(track) - 1])
    playlist = next(name for name, entry in paths.items() if entry["kind"] == "playlist")
    assert (managed / playlist).read_text().splitlines() == ["#EXTM3U", tracks["1"], tracks["1"]]
    assert {p.name for p in managed.iterdir()} == set(paths) | {".wapititune-manifest.json"}
    assert {p.name for p in target.iterdir()} == {"unrelated.mp3", "Wapititune Sync"}
    print("Android real Qt copy, exact selected bytes A+C, M3U8 A+A, no B, unrelated file untouched: PASS")


def verify_portable(target, files):
    exports=[p for p in target.iterdir() if p.is_dir() and p.name.startswith("Wapititune Export - ")]
    assert len(exports)==1 and not (target/"Wapititune Sync").exists(), exports
    export=exports[0];manifest=json.loads((export/"WAPITITUNE-EXPORT.json").read_text())
    assert manifest["owner"]=="Wapititune Portable Export"
    entries=manifest["entries"]
    tracks={e["id"]:name for name,e in entries.items() if e["kind"]=="track"}
    assert set(tracks)=={"1","3"}
    for track,name in tracks.items():assert digest(export/name)==digest(files[int(track)-1])
    playlist=next(name for name,e in entries.items() if e["kind"]=="playlist")
    assert (export/playlist).read_text().splitlines()==["#EXTM3U",tracks["1"],tracks["1"]]
    sums=(export/"SHA256SUMS").read_text().splitlines()
    assert len(sums)==len(entries)+1
    for line in sums:
        checksum,name=line.split("  ",1)
        assert "/" not in name and digest(export/name)==checksum, name
    assert {p.name for p in export.iterdir()}==set(entries)|{"WAPITITUNE-EXPORT.json","SHA256SUMS"}
    assert {p.name for p in target.iterdir()}=={"unrelated.mp3",export.name}
    print("Android portable real Qt snapshot, relative M3U8, exact SHA256, no managed folder: PASS")


def verify_cd(target):
    albums = [d for d in target.iterdir() if d.is_dir()]
    assert len(albums) == 1, albums
    album = albums[0]
    assert album.name == "Fictif - Synthetic CD", album.name
    tracks = list(album.iterdir())
    assert len(tracks) == 1 and tracks[0].suffix == ".flac", tracks
    probe = subprocess.run(["/usr/bin/ffprobe", "-v", "error", "-show_entries",
                            "stream=codec_name,channels,sample_rate:format_tags", "-of", "json", str(tracks[0])],
                           check=True, capture_output=True, text=True)
    result = json.loads(probe.stdout)
    assert result["streams"] == [{"codec_name": "flac", "sample_rate": "44100", "channels": 2}], result
    tags = {k.lower(): v for k, v in result["format"]["tags"].items()}
    assert tags["album"] == "Synthetic CD" and tags["artist"] == "Fictif" and tags["date"] == "2001"
    assert tags["track"] == "1/2", tags
    assert not any(p.name.startswith(".wapititune-cd-") for p in target.iterdir())
    print("CD real Qt mock TOC, one chosen FLAC track and tags verified, no other files: PASS")


def run(which, output_dir):
    mode = {"android": "android-folder-smoke", "portable":"android-portable-smoke", "cd": "cd-import-mock"}[which]
    with tempfile.TemporaryDirectory(prefix="wapititune-device-qt-smoke-") as temp:
        root = Path(temp).resolve()
        (root / "synthetic-fixture.marker").write_text("Wapititune synthetic silence test only\n")
        catalog, files = synthetic_catalog(root)
        originals = {p: digest(p) for p in files}
        catalog_hash = digest(catalog)
        target = root / (("android" if which=="portable" else which) + "-target")
        target.mkdir()
        (target / "unrelated.mp3").write_bytes(b"sentinel: unrelated test file")
        capture = root / (which + ".png")
        env = {k:v for k,v in os.environ.items() if not k.startswith("ROCKDOCK_QT_")}
        env.update({
            "QT_QPA_PLATFORM": "offscreen",
            "QT_QUICK_BACKEND": "software",
            "QT_QUICK_CONTROLS_STYLE": "Fusion",
            "XDG_CONFIG_HOME": str(root / "config"),
            "ROCKDOCK_QT_CAPTURE": str(capture),
            "ROCKDOCK_QT_CAPTURE_MODE": mode,
            "ROCKDOCK_QT_TEST_APPEND": str(target),
        })
        result = subprocess.run([str(BIN), str(catalog)], env=env, capture_output=True, text=True, timeout=90)
        print(result.stdout, result.stderr)
        assert result.returncode == 0, (mode, result.returncode)
        assert capture.stat().st_size > 5000
        assert (target / "unrelated.mp3").read_bytes() == b"sentinel: unrelated test file"
        assert all(digest(p) == before for p, before in originals.items())
        assert digest(catalog) == catalog_hash, "source library modified"
        if which == "android":
            verify_android(target, files)
        elif which=="portable":
            verify_portable(target,files)
        else:
            verify_cd(target)
        if output_dir:
            destination = output_dir / capture.name
            assert not destination.exists(), "capture destination already exists"
            shutil.copyfile(capture, destination)


if __name__ == "__main__":
    choice = sys.argv[1] if len(sys.argv) > 1 else "all"
    out = Path(sys.argv[2]).resolve() if len(sys.argv) > 2 else None
    if out:
        out.mkdir(parents=True, exist_ok=True)
    for which in (("android","portable","cd") if choice == "all" else (choice,)):
        run(which, out)
