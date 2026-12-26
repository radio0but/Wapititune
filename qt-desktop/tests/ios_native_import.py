#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Synthetic Qt native ITL copied-Music playlist smoke; no actual device/media.
Build core CLI, Qt and the laboratory itl_constructor_probe example first.
"""
import json
import os
from pathlib import Path
import sqlite3
import subprocess
import tempfile

from ios_fixture import make_fixture

ROOT = Path(__file__).resolve().parents[2]
CORE = Path(os.environ.get("ROCKDOCK_CORE_TEST_BIN", ROOT / "target/debug/rockdock"))
PROBE = Path(os.environ.get("ROCKDOCK_ITL_CONSTRUCTOR_EXAMPLE", ROOT / "target/debug/examples/itl_constructor_probe"))
QT = Path(os.environ.get("ROCKDOCK_QT_TEST_BIN", ROOT / "qt-desktop/target/debug/rockdock-qt"))


def run(*args, env=None):
    result = subprocess.run([str(a) for a in args], env=env, capture_output=True, text=True, timeout=60)
    assert result.returncode == 0, (result.stdout, result.stderr)
    return result


def signed_pid(pid):
    return int.from_bytes(bytes.fromhex(pid), "big", signed=True)


with tempfile.TemporaryDirectory(prefix="wapititune-ios-native-qt-") as tmp:
    d = Path(tmp)
    original, owned, snapshot = d / "original.itl", d / "owned.itl", d / "synthetic.sqlitedb"
    spec = d / "spec.json"
    spec.write_text(json.dumps({
        "name": "Synthetic for native iPad import",
        "management_uri": "file://localhost/lab/management/",
        "tracks": [
            {"source_id": 1, "name": "Route de nuit", "artist": "Groupe fictif", "album": "Album fictif",
             "location": "file://localhost/lab/media/a.mp3", "native_path": "/lab/media/a.mp3", "format": "mp3", "duration": 3000, "size": 100},
            {"source_id": 2, "name": "Virage nord", "artist": "Groupe fictif", "album": "Album fictif",
             "location": "file://localhost/lab/media/b.mp3", "native_path": "/lab/media/b.mp3", "format": "mp3", "duration": 3000, "size": 200},
        ],
        "playlists": [{"name": "Unrelated existing list", "members": [1, 2, 1]}],
    }))
    report = json.loads(run(PROBE, spec, original).stdout)
    mapping = {t["source_id"]: t for t in report["tracks"]}
    original_before = original.read_bytes()
    run(CORE, "itl-editable-copy", original, owned)
    db = make_fixture(snapshot, False)
    db.execute("DELETE FROM container_item WHERE container_item_pid=4")
    for source_id in (1, 2):
        db.execute("UPDATE item_store SET sync_id=? WHERE item_pid=?", (signed_pid(mapping[source_id]["persistent_id"]), source_id))
    db.commit()
    wal = Path(str(snapshot) + "-wal")
    args = dict(os.environ, QT_QPA_PLATFORM="offscreen", QT_QUICK_BACKEND="software",
                XDG_CONFIG_HOME=str(d / "config"), XDG_CACHE_HOME=str(d / "cache"),
                ROCKDOCK_QT_CAPTURE=str(d / "native-ios.png"), ROCKDOCK_QT_CAPTURE_MODE="iosnative",
                ROCKDOCK_QT_TEST_IOS_DB=str(snapshot), ROCKDOCK_QT_TEST_IOS_WAL=str(wal))
    snapshot_before = (snapshot.read_bytes(), wal.read_bytes())
    app = run(QT, owned, env=args)
    print(app.stdout, app.stderr)
    assert (d / "native-ios.png").exists()
    assert original.read_bytes() == original_before
    assert snapshot_before == (snapshot.read_bytes(), wal.read_bytes())
    backups = list(d.glob(".wapititune-edit-backup-*.itl"))
    assert len(backups) == 1 and backups[0].read_bytes() == original_before
    projection = d / "verified.sqlite"
    run(CORE, "import-itl-experimental", owned, projection)
    with sqlite3.connect(projection) as conn:
        lists = dict(conn.execute("SELECT name,ordinal FROM playlists"))
        members = [int(row[0]) for row in conn.execute("SELECT track_id FROM playlist_items WHERE playlist_ordinal=? ORDER BY position", (lists["Synthetic owned iPad list"],))]
        original_members = [int(row[0]) for row in conn.execute("SELECT track_id FROM playlist_items WHERE playlist_ordinal=? ORDER BY position", (lists["Unrelated existing list"],))]
        assert members == [mapping[2]["track_id"], mapping[1]["track_id"], mapping[2]["track_id"]]
        assert original_members == [mapping[1]["track_id"], mapping[2]["track_id"], mapping[1]["track_id"]]
    db.close()
    print("Native ITL source snapshots and unrelated playlist unchanged; reviewed A–B–A saved with exact previous ITL backup.")
