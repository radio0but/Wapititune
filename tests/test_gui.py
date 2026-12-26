# SPDX-License-Identifier: AGPL-3.0-only
"""Small offscreen tests. No display, audio or USB access."""
import os
os.environ.setdefault("QT_QPA_PLATFORM", "offscreen")
import plistlib
import tempfile
import unittest
from pathlib import Path
try:
    from PyQt5 import QtCore, QtWidgets
    from rockdock.gui import RockDockWindow
except ImportError:
    QtWidgets = None


@unittest.skipIf(QtWidgets is None, "PyQt5 not installed")
class GUIPrototypeTest(unittest.TestCase):
    @classmethod
    def setUpClass(cls):
        cls.app = QtWidgets.QApplication.instance() or QtWidgets.QApplication([])

    def setUp(self):
        self.win = RockDockWindow()
        self.addCleanup(self.win.close)

    def test_demo_filter_and_selection(self):
        self.assertEqual(self.win.table.rowCount(), 12)
        self.win.search.setText("Copper Canyon")
        self.assertEqual(self.win.table.rowCount(), 4)
        self.win.table.selectRow(0)
        self.assertIn("Copper Canyon", self.win.current_sub.text())

    def test_playlist_order_and_sort(self):
        self.win.nav = ("playlist", 1)
        self.win.refresh()
        self.assertEqual([self.win.table.item(i, 1).data(QtCore.Qt.UserRole)["track_id"]
                          for i in range(self.win.table.rowCount())], [5, 1, 9, 7, 2])
        self.win.table.sortItems(8, QtCore.Qt.AscendingOrder)
        vals = [int(self.win.table.item(i, 8).text()) for i in range(self.win.table.rowCount())]
        self.assertEqual(vals, sorted(vals))

    def test_real_import_adapter_with_synthetic_fixture(self):
        with tempfile.TemporaryDirectory() as tmp:
            p = Path(tmp) / "test.xml"
            p.write_bytes(plistlib.dumps({"Tracks": {"1": {"Track ID": 1, "Name": "Fictional song"}},
                                         "Playlists": [{"Name": "Child", "Playlist Persistent ID": "C",
                                                        "Parent Persistent ID": "P", "Playlist Items": [{"Track ID": 1}]},
                                                       {"Name": "Parent", "Folder": True, "Playlist Persistent ID": "P"}]}))
            before = p.read_bytes()
            self.assertTrue(self.win.import_file(p))
            self.assertEqual(self.win.table.rowCount(), 1)
            self.assertFalse(self.win.is_demo)
            parent = self.win.tree.topLevelItem(1).child(0)
            self.assertEqual(parent.childCount(), 1)
            self.assertIn("Child", parent.child(0).text(0))
            self.assertEqual(p.read_bytes(), before)


if __name__ == "__main__":
    unittest.main()
