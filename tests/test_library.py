# SPDX-License-Identifier: AGPL-3.0-only
import datetime
import hashlib
import json
import plistlib
import subprocess
import sys
import tempfile
import unittest
from pathlib import Path

from rockdock.library import file_uri_path, map_path, parse_mapping, read_library, LibraryError


class ImportTest(unittest.TestCase):
    def setUp(self):
        self.tmp = tempfile.TemporaryDirectory()
        self.addCleanup(self.tmp.cleanup)
        self.source = Path(self.tmp.name) / "synthetic.xml"
        self.data = {
            "Library Persistent ID": "ABCDEF1234567890",
            "Tracks": {
                "11": {"Track ID": 11, "Persistent ID": "TRACKPERSISTENT1", "Name": "Synthetic song A",
                       "Artist": "Example", "Album": "Example album", "Genre": "Rock",
                       "Rating": 80, "Play Count": 12, "Track Number": 2, "Total Time": 200000,
                       "Date Added": datetime.datetime(2020, 1, 2),
                       "Custom Metadata": {"value": 4},
                       "Location": "file://localhost/C:/Music/Album/Fran%C3%A7ais%20A.mp3"},
                "17": {"Track ID": 17, "Name": "Synthetic song B", "Location": "https://example.test/a"}
            },
            "Playlists": [
                {"Name": "Rock", "Playlist ID": 101, "Playlist Persistent ID": "F", "Folder": True},
                {"Name": "Favorites", "Playlist ID": 102, "Playlist Persistent ID": "P",
                 "Parent Persistent ID": "F",
                 "Playlist Items": [{"Track ID": 17}, {"Track ID": 11}, {"Track ID": 17}, {"Track ID": 99}]},
                {"Name": "Smart", "Playlist Persistent ID": "S", "Parent Persistent ID": "F",
                 "Smart Info": b"abc", "Smart Criteria": b"xyz"}
            ]
        }
        self.source.write_bytes(plistlib.dumps(self.data))

    def test_hierarchy_and_metadata(self):
        report = read_library(self.source, [parse_mapping("c:/music=/mnt/library")])
        self.assertEqual(report["library_metadata"]["Library Persistent ID"], "ABCDEF1234567890")
        a = report["tracks"][0]
        self.assertEqual(a["persistent_id"], "TRACKPERSISTENT1")
        self.assertEqual(a["linux_path"], "/mnt/library/Album/Français A.mp3")
        self.assertEqual(a["metadata"]["Rating"], 80)
        self.assertEqual(a["metadata"]["Play Count"], 12)
        self.assertEqual(a["metadata"]["Artist"], "Example")
        self.assertEqual(a["metadata"]["Custom Metadata"], {"value": 4})
        self.assertEqual(a["metadata"]["Date Added"]["value"], "2020-01-02T00:00:00Z")
        self.assertIsNone(report["tracks"][1]["linux_path"])
        folder, p, smart = report["playlists"]
        self.assertTrue(folder["folder"])
        self.assertEqual(p["playlist_id"], 102)
        self.assertEqual(p["parent_persistent_id"], "F")
        self.assertEqual([entry["track_id"] for entry in p["items"]], [17, 11, 17, 99])
        self.assertFalse(p["items"][-1]["resolved"])
        self.assertTrue(smart["smart"])
        self.assertEqual(smart["metadata"]["Smart Info"]["base64"], "YWJj")
        self.assertEqual(len(report["warnings"]), 2)

    def test_cli_read_only(self):
        before = hashlib.sha256(self.source.read_bytes()).hexdigest()
        run = subprocess.run([sys.executable, "-m", "rockdock", "import-xml", str(self.source),
                              "--map", "C:/Music=/tmp/music", "--json"], capture_output=True, text=True)
        self.assertEqual(run.returncode, 0, run.stderr)
        self.assertEqual(len(json.loads(run.stdout)["tracks"]), 2)
        self.assertEqual(hashlib.sha256(self.source.read_bytes()).hexdigest(), before)

    def test_binary_plist_not_itl(self):
        self.source.write_bytes(plistlib.dumps(self.data, fmt=plistlib.FMT_BINARY))
        self.assertEqual(len(read_library(self.source)["tracks"]), 2)

    def test_broken_plist(self):
        self.source.write_text("<?xml version='1.0'?><plist><dict>")
        with self.assertRaises(LibraryError):
            read_library(self.source)

    def test_bad_types_and_duplicate(self):
        self.data["Tracks"]["99"] = {"Track ID": 11}
        self.source.write_bytes(plistlib.dumps(self.data))
        with self.assertRaisesRegex(LibraryError, "Duplicate Track ID"):
            read_library(self.source)

    def test_missing_parent(self):
        self.data["Playlists"][1]["Parent Persistent ID"] = "NOPE"
        self.source.write_bytes(plistlib.dumps(self.data))
        self.assertIn("Playlist 1: unresolved parent playlist", read_library(self.source)["warnings"])


class MappingTest(unittest.TestCase):
    def test_uri_forms(self):
        self.assertEqual(file_uri_path("file:///home/test/A%20B.ogg"), "/home/test/A B.ogg")
        self.assertEqual(file_uri_path("file:///D:/my%20music/A.mp3"), "D:/my music/A.mp3")
        self.assertEqual(file_uri_path("file://musicserver/share/A.mp3"), "//musicserver/share/A.mp3")
        self.assertIsNone(file_uri_path("file:///a%00b"))
        self.assertIsNone(file_uri_path("file:///a%FFb"))
        self.assertIsNone(file_uri_path("https://example.test/a"))

    def test_prefix_boundary_and_order(self):
        mappings = [parse_mapping("C:/=/media/drive"), parse_mapping("c:/music=/mnt/music"),
                    parse_mapping("C:/Music/Album=/tmp/album")]
        self.assertEqual(map_path("C:/Music/Album/A.mp3", mappings), "/tmp/album/A.mp3")
        self.assertEqual(map_path("c:/Music/A.mp3", mappings), "/mnt/music/A.mp3")
        self.assertEqual(map_path("c:/Music2/A.mp3", mappings), "/media/drive/Music2/A.mp3")
        self.assertIsNone(map_path("C:/Music/../secret", mappings))
        self.assertIsNone(map_path("C:/Music/A.mp3", []))

    def test_unc_and_POSIX(self):
        self.assertEqual(map_path("//Server/Share/A.mp3", [parse_mapping("//server/share=/tmp/media")]), "/tmp/media/A.mp3")
        self.assertIsNone(map_path("//Server/Share/A.mp3", []))
        self.assertEqual(map_path("/home/test/a.mp3", []), "/home/test/a.mp3")
        self.assertEqual(map_path("/home/test/a.mp3", [parse_mapping("/=/mnt/root")]), "/mnt/root/home/test/a.mp3")
        with self.assertRaises(LibraryError):
            parse_mapping("C:/Music=relative")
        with self.assertRaises(LibraryError):
            parse_mapping("C:/Music=/tmp/../bad")


if __name__ == "__main__":
    unittest.main()
