# SPDX-License-Identifier: AGPL-3.0-only
"""Native read-only desktop prototype with a familiar music-library layout."""
from __future__ import annotations

from pathlib import Path
import sys
from PyQt5 import QtCore, QtGui, QtWidgets as W
from .library import LibraryError, read_library


def demo_library():
    """Entirely fictional metadata. No media paths or audio are included."""
    tracks = []
    albums = [
        ("Les Lanternes", "Route de minuit", 1978, ["Plein phare", "La route de minuit", "Dernier virage", "Néon dans la pluie"]),
        ("Copper Canyon", "Dust & Echoes", 1982, ["Roadside Echo", "Silver Highway", "At the Crossroads", "Morning Engine"]),
        ("Electric Pines", "Northbound", 1991, ["Northern Signal", "Blue Mountain", "Open Road", "After the Storm"]),
    ]
    for ai, (artist, album, year, names) in enumerate(albums):
        for i, name in enumerate(names):
            tid = ai * 4 + i + 1
            tracks.append({"track_id": tid, "persistent_id": f"DEMO{tid:04}", "source_uri": None,
                           "source_path": None, "linux_path": None, "metadata": {
                               "Name": name, "Artist": artist, "Album": album, "Genre": "Rock",
                               "Year": year, "Track Number": i + 1, "Total Time": (188 + tid * 13) * 1000,
                               "Rating": [80, 100, 60, 100][i], "Play Count": (tid * 7) % 24,
                           }})
    def playlist(name, pid, ids=(), parent=None, folder=False):
        return {"name": name, "persistent_id": pid, "parent_persistent_id": parent,
                "folder": folder, "items": [{"track_id": tid, "resolved": True} for tid in ids]}
    return {"tracks": tracks, "warnings": [], "playlists": [
        playlist("Mes favoris", "P1", [2, 4, 8, 10]),
        playlist("En voiture", "P2", [5, 1, 9, 7, 2]),
        playlist("Collections", "F1", folder=True),
        playlist("Rock des années 70", "P3", [1, 2, 3, 4], parent="F1"),
        playlist("Rock des années 80", "P4", [5, 6, 7, 8], parent="F1"),
        playlist("Rock des années 90", "P5", [9, 10, 11, 12], parent="F1"),
    ]}


class SortItem(W.QTableWidgetItem):
    def __init__(self, display, value=None):
        super().__init__(str(display))
        self.value = str(display).casefold() if value is None else value

    def __lt__(self, other):
        if isinstance(other, SortItem):
            return self.value < other.value
        return super().__lt__(other)


def number(value):
    return value if type(value) is int else 0


def duration(ms):
    s = max(0, number(ms)) // 1000
    return f"{s // 60}:{s % 60:02}"


class RockDockWindow(W.QMainWindow):
    def __init__(self, library=None):
        super().__init__()
        self.setWindowTitle("RockDock · Bibliothèque musicale")
        self.setMinimumSize(760, 480)
        self.resize(1180, 760)
        self.library = library if library is not None else demo_library()
        self.is_demo = library is None
        self.nav = ("all", None)
        self.setStyleSheet("""
            QMainWindow, QWidget#root { background: #fafbfc; color: #202431; }
            QFrame#toolbar { background: #edf0f4; border-bottom: 1px solid #c9ced6; }
            QFrame#sidebar { background: #e8ebf0; border-right: 1px solid #cbd2db; }
            QFrame#nowPlaying { background: #fbfcfd; border: 1px solid #d0d6de; border-radius: 7px; }
            QLabel#brand { font-size: 21px; font-weight: 700; color: #223047; }
            QLabel#heading { font-size: 23px; font-weight: 700; color: #223047; }
            QLabel#muted { color: #586779; }
            QLabel#badge { color: #536174; background: #eef1f5; padding: 4px 9px; border-radius: 4px; }
            QPushButton { padding: 6px 12px; border: 1px solid #b7c0cd; border-radius: 5px; background: #fdfdfe; }
            QPushButton:hover { background: #e6eefb; }
            QPushButton:disabled { color: #8c96a4; background: #e8ebf0; }
            QLineEdit { border: 1px solid #bec7d3; background: white; padding: 7px 10px; border-radius: 6px; }
            QTreeWidget { background: transparent; border: none; outline: none; }
            QTreeWidget::item { min-height: 26px; padding: 2px 5px; }
            QTreeWidget::item:selected { background: #cbdcf5; color: #173d71; }
            QTableWidget { background: #ffffff; alternate-background-color: #f2f5f8; border: 1px solid #d6dce3; gridline-color: #e9edf1; selection-background-color: #dbeaff; selection-color: #153c70; }
            QHeaderView::section { background: #e8edf3; color: #354155; border: none; border-right: 1px solid #d8dfe7; border-bottom: 1px solid #c9d2de; padding: 7px; font-weight: 600; }
            QStatusBar { background: #e8ebf0; color: #465365; }
            QFrame#notice { background: #edf2f8; border: 1px solid #dbe3ed; border-radius: 6px; }
        """)
        self._build()
        self.load_library(self.library, self.is_demo)

    def _label(self, text, name=None):
        label = W.QLabel(text)
        if name:
            label.setObjectName(name)
        return label

    def _build(self):
        root = W.QWidget(objectName="root")
        self.setCentralWidget(root)
        main = W.QVBoxLayout(root)
        main.setContentsMargins(0, 0, 0, 0)
        main.setSpacing(0)

        toolbar = W.QFrame(objectName="toolbar")
        top = W.QHBoxLayout(toolbar)
        top.setContentsMargins(16, 12, 16, 12)
        top.setSpacing(11)
        top.addWidget(self._label("◉ RockDock", "brand"))
        controls = W.QHBoxLayout()
        controls.setSpacing(4)
        for title, icon in [("Précédent", W.QStyle.SP_MediaSkipBackward),
                            ("Lecture", W.QStyle.SP_MediaPlay),
                            ("Suivant", W.QStyle.SP_MediaSkipForward)]:
            btn = W.QToolButton()
            btn.setIcon(self.style().standardIcon(icon))
            btn.setIconSize(QtCore.QSize(21, 21))
            btn.setToolTip(title + " · Lecture indisponible dans ce prototype")
            btn.setAccessibleName(title)
            btn.setEnabled(False)
            controls.addWidget(btn)
        top.addLayout(controls)
        top.addStretch(1)
        now = W.QFrame(objectName="nowPlaying")
        n = W.QVBoxLayout(now)
        n.setContentsMargins(18, 8, 18, 8)
        self.current = self._label("Aucun morceau sélectionné")
        self.current.setAlignment(QtCore.Qt.AlignCenter)
        self.current.setMinimumWidth(210)
        self.current_sub = self._label("Sélectionnez un titre dans la bibliothèque", "muted")
        self.current_sub.setAlignment(QtCore.Qt.AlignCenter)
        n.addWidget(self.current)
        n.addWidget(self.current_sub)
        slider = W.QSlider(QtCore.Qt.Horizontal)
        slider.setEnabled(False)
        slider.setAccessibleName("Position de lecture")
        n.addWidget(slider)
        top.addWidget(now, 2)
        top.addStretch(1)
        self.search = W.QLineEdit()
        self.search.setPlaceholderText("Rechercher…")
        self.search.setClearButtonEnabled(True)
        self.search.setAccessibleName("Rechercher dans la bibliothèque")
        self.search.setMaximumWidth(250)
        self.search.textChanged.connect(self.refresh)
        top.addWidget(self.search, 1)
        main.addWidget(toolbar)

        split = W.QSplitter(QtCore.Qt.Horizontal)
        left = W.QFrame(objectName="sidebar")
        lv = W.QVBoxLayout(left)
        lv.setContentsMargins(10, 12, 10, 12)
        lv.setSpacing(8)
        self.open_btn = W.QPushButton("Importer une bibliothèque…")
        self.open_btn.clicked.connect(self.open_library)
        lv.addWidget(self.open_btn)
        self.tree = W.QTreeWidget()
        self.tree.setHeaderHidden(True)
        self.tree.setAccessibleName("Navigation : bibliothèque et listes de lecture")
        self.tree.setIndentation(17)
        self.tree.currentItemChanged.connect(self.nav_changed)
        lv.addWidget(self.tree, 1)
        device_label = self._label("APPAREILS", "muted")
        lv.addWidget(device_label)
        lv.addWidget(self._label("  ⊘  Détection non disponible"))
        sync = W.QPushButton("Synchroniser")
        sync.setEnabled(False)
        sync.setToolTip("Synchronisation USB non implémentée")
        lv.addWidget(sync)
        lv.addWidget(self._label("USB · Fonctionnalité prévue", "muted"))
        left.setMinimumWidth(190)
        split.addWidget(left)

        content = W.QWidget()
        right = W.QVBoxLayout(content)
        right.setContentsMargins(20, 16, 20, 12)
        right.setSpacing(10)
        header = W.QHBoxLayout()
        self.heading = self._label("Morceaux", "heading")
        header.addWidget(self.heading)
        header.addStretch()
        self.badge = self._label("LECTURE SEULE", "badge")
        header.addWidget(self.badge)
        right.addLayout(header)
        self.description = self._label("", "muted")
        self.description.setWordWrap(True)
        right.addWidget(self.description)
        self.table = W.QTableWidget(0, 10)
        self.table.setHorizontalHeaderLabels(["N°", "Titre", "Artiste", "Album", "Durée", "Genre",
                                             "Année", "Note", "Écoutes", "Chemin"])
        self.table.setEditTriggers(W.QAbstractItemView.NoEditTriggers)
        self.table.setSelectionBehavior(W.QAbstractItemView.SelectRows)
        self.table.setSelectionMode(W.QAbstractItemView.SingleSelection)
        self.table.setAlternatingRowColors(True)
        self.table.setShowGrid(False)
        self.table.verticalHeader().setVisible(False)
        self.table.verticalHeader().setDefaultSectionSize(29)
        self.table.horizontalHeader().setStretchLastSection(True)
        self.table.horizontalHeader().setSectionsMovable(True)
        for i, w in enumerate([43, 218, 150, 174, 66, 67, 61, 94, 72, 110]):
            self.table.setColumnWidth(i, w)
        self.table.setSortingEnabled(True)
        self.table.itemSelectionChanged.connect(self.selection_changed)
        right.addWidget(self.table, 1)

        banner = W.QFrame(objectName="notice")
        notice = W.QHBoxLayout(banner)
        notice.setContentsMargins(12, 10, 12, 10)
        text = self._label("Bibliothèque en lecture seule  ·  Les fichiers audio et les appareils ne seront pas modifiés.", "muted")
        text.setWordWrap(True)
        notice.addWidget(text)
        right.addWidget(banner)
        split.addWidget(content)
        split.setStretchFactor(1, 1)
        split.setSizes([235, 945])
        main.addWidget(split, 1)

        self.status = self.statusBar()
        self.status.setSizeGripEnabled(True)
        m = self.menuBar().addMenu("&Fichier")
        act = m.addAction("Importer une bibliothèque XML…", self.open_library)
        act.setShortcut("Ctrl+O")
        m.addAction("Ouvrir la bibliothèque de démonstration", lambda: self.load_library(demo_library(), True))
        m.addSeparator()
        m.addAction("Quitter", self.close, "Ctrl+Q")
        help_menu = self.menuBar().addMenu("&Aide")
        help_menu.addAction("À propos de RockDock", self.show_about)

    def show_about(self):
        W.QMessageBox.about(self, "À propos de RockDock",
                            "<h2>RockDock</h2><p>Prototype natif pour GNU/Linux.</p>"
                            "<p>Conçu par Marc-André Legault et développé avec l’assistance "
                            "des outils d’IA d’OpenAI : ChatGPT, Codex et Dot.</p>"
                            "<p>Licence libre AGPLv3 (version 3 uniquement).</p>"
                            "<p>Projet indépendant, non affilié à Apple. Aucun code propriétaire Apple.</p>")

    def _tree_item(self, parent, name, data=None):
        item = W.QTreeWidgetItem(parent, [name])
        if data is not None:
            item.setData(0, QtCore.Qt.UserRole, data)
        else:
            item.setFlags(item.flags() & ~QtCore.Qt.ItemIsSelectable)
            f = item.font(0)
            f.setBold(True)
            item.setFont(0, f)
        return item

    def load_library(self, library, is_demo=False):
        self.library, self.is_demo = library, is_demo
        self.tracks = {t["track_id"]: t for t in library["tracks"]}
        self.tree.blockSignals(True)
        self.tree.clear()
        lib = self._tree_item(self.tree, "BIBLIOTHÈQUE")
        all_item = self._tree_item(lib, "♫  Morceaux", ("all", None))
        for label, meta, key in [("Albums", "Album", "album"), ("Artistes", "Artist", "artist")]:
            group = self._tree_item(lib, label, (key, None))
            vals = sorted({str(t["metadata"].get(meta) or "Inconnu") for t in library["tracks"]}, key=str.casefold)
            for v in vals:
                self._tree_item(group, v, (key, v))
        lib.setExpanded(True)
        lists = self._tree_item(self.tree, "LISTES DE LECTURE")
        by_key = {}
        playlist_items = []
        for index, p in enumerate(library["playlists"]):
            label = ("▸ " if p.get("folder") else "♫  ") + str(p.get("name") or "Sans nom")
            item = self._tree_item(lists, label, ("playlist", index))
            playlist_items.append(item)
            if p.get("persistent_id"):
                by_key[p["persistent_id"]] = item
        # Preserve hierarchy even when a child precedes its parent. Reject cycles
        # in the navigation representation without discarding source metadata.
        for index, p in enumerate(library["playlists"]):
            item = playlist_items[index]
            parent_id = p.get("parent_persistent_id")
            parent = by_key.get(parent_id) if isinstance(parent_id, str) else None
            if parent is not None:
                ancestor = parent
                while ancestor is not None and ancestor is not item:
                    ancestor = ancestor.parent()
                if ancestor is item:
                    continue
                lists.removeChild(item)
                parent.addChild(item)
                parent.setExpanded(True)
        lists.setExpanded(True)
        self.tree.setCurrentItem(all_item)
        self.tree.blockSignals(False)
        self.nav = ("all", None)
        self.search.clear()
        self.refresh()

    def open_library(self):
        path, _ = W.QFileDialog.getOpenFileName(self, "Ouvrir une bibliothèque iTunes exportée",
                                                "", "Bibliothèques plist (*.xml *.plist);;Tous les fichiers (*)")
        if path:
            self.import_file(path)

    def import_file(self, path):
        try:
            lib = read_library(Path(path))
        except LibraryError as e:
            W.QMessageBox.warning(self, "Impossible d'importer la bibliothèque", str(e))
            return False
        self.load_library(lib)
        return True

    def nav_changed(self, item, previous=None):
        if item is not None:
            nav = item.data(0, QtCore.Qt.UserRole)
            if nav:
                self.nav = nav
                self.refresh()

    def refresh(self):
        if not hasattr(self, "table"):
            return
        kind, val = self.nav
        tracks = list(self.tracks.values())
        title = "Morceaux"
        if kind == "playlist":
            p = self.library["playlists"][val]
            tracks = [self.tracks[e["track_id"]] for e in p["items"] if e["track_id"] in self.tracks]
            title = p.get("name") or "Liste de lecture"
        elif kind in ("album", "artist"):
            key = "Album" if kind == "album" else "Artist"
            title = str(val) if val is not None else ("Albums" if kind == "album" else "Artistes")
            if val is not None:
                tracks = [t for t in tracks if str(t["metadata"].get(key) or "Inconnu") == val]
        query = self.search.text().strip().casefold()
        if query:
            tracks = [t for t in tracks if query in " ".join(str(t["metadata"].get(k, "")) for k in
                       ("Name", "Artist", "Album", "Genre", "Year")).casefold()]
        self.heading.setText(title)
        self.description.setText("Collection fictive · Aucun fichier audio inclus" if self.is_demo else
                                 "Bibliothèque importée · Les chemins sont uniquement indicatifs.")
        self.table.setSortingEnabled(False)
        self.table.clearContents()
        self.table.setRowCount(len(tracks))
        for row, t in enumerate(tracks):
            m = t["metadata"]
            rating = max(0, min(5, int(round(number(m.get("Rating")) / 20))))
            data = [(m.get("Track Number", ""), number(m.get("Track Number"))),
                    (m.get("Name", "Sans titre"), None), (m.get("Artist", ""), None), (m.get("Album", ""), None),
                    (duration(m.get("Total Time")), number(m.get("Total Time"))), (m.get("Genre", ""), None),
                    (m.get("Year", ""), number(m.get("Year"))),
                    ("★" * rating + "☆" * (5-rating), rating), (m.get("Play Count", 0), number(m.get("Play Count"))),
                    ("Démo" if self.is_demo else (t.get("linux_path") or "Non mappé"), None)]
            for col, (display, value) in enumerate(data):
                item = SortItem(display, value)
                item.setData(QtCore.Qt.UserRole, t)
                if col in (0, 4, 6, 7, 8):
                    item.setTextAlignment(QtCore.Qt.AlignCenter)
                if col == 7:
                    item.setForeground(QtGui.QColor("#b27b23"))
                self.table.setItem(row, col, item)
        # Source playlist order should remain visible until the user explicitly sorts.
        if kind == "playlist":
            self.table.horizontalHeader().setSortIndicator(-1, QtCore.Qt.AscendingOrder)
        else:
            self.table.horizontalHeader().setSortIndicator(2, QtCore.Qt.AscendingOrder)
        self.table.setSortingEnabled(True)
        self.selection_changed()
        self.status.showMessage(f"{len(tracks)} morceau(x) · {sum(number(t['metadata'].get('Total Time')) for t in tracks) // 60000} min · "
                                f"{len(self.library['playlists'])} liste(s) · {len(self.library['warnings'])} avertissement(s)")

    def selection_changed(self):
        selected = self.table.selectedItems()
        if selected:
            t = selected[0].data(QtCore.Qt.UserRole)
            m = t["metadata"]
            self.current.setText(str(m.get("Name") or "Sans titre"))
            self.current_sub.setText(str(m.get("Artist") or "Artiste inconnu") + " · " + duration(m.get("Total Time")))
        else:
            self.current.setText("Aucun morceau sélectionné")
            self.current_sub.setText("Sélectionnez un titre dans la bibliothèque")


def run_gui(argv=None):
    app = W.QApplication.instance() or W.QApplication(sys.argv[:1])
    app.setApplicationName("RockDock")
    app.setFont(QtGui.QFont("Noto Sans", 10))
    window = RockDockWindow()
    window.show()
    return app.exec_()
