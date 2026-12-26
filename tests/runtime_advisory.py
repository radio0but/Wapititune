#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
"""Mocked SDK/preflight tests. No real binary, Qt plugin, device or media loading."""
import os
from pathlib import Path
import shutil
import subprocess
import tempfile
import unittest

SCRIPT = Path(__file__).resolve().parents[1] / 'scripts/check-family-runtime.sh'
MODULES = ('QtQuick', 'QtQuick/Window', 'QtQuick/Controls', 'QtQuick/Layouts',
           'QtQuick/Dialogs', 'QtMultimedia', 'QtCore')

class RuntimeAdvisory(unittest.TestCase):
    def setUp(self):
        self.temp = tempfile.TemporaryDirectory(prefix='wapititune-runtime-fixture-')
        self.addCleanup(self.temp.cleanup)
        self.root = Path(self.temp.name)
        self.tools = self.root / 'tools'
        self.tools.mkdir()
        shutil.copyfile(SCRIPT, self.root / 'check-runtime')
        (self.root / 'RUNTIME.txt').write_text('Qt version: 6.12.1\n')
        for module in MODULES:
            dest = self.root / 'qml' / module
            dest.mkdir(parents=True, exist_ok=True)
            (dest / 'qmldir').touch()
        self.tool('uname', 'case "$1" in -m) echo x86_64;; -s) echo Linux;; esac')
        self.tool('qmake6', '''case "$2" in
        QT_VERSION) echo "$MOCK_VERSION";;
        QT_INSTALL_QML) echo "$FIXTURE/qml";;
        QT_INSTALL_PLUGINS) [ "$MOCK_PLUGIN_ROOT" != unknown ] && echo "$FIXTURE/plugins";;
        *) exit 1;; esac''')
        self.tool('ldd', '''case "$2" in
        */bin/*) [ "$MOCK_CORE" = ok ] && echo 'core dependency' || echo 'undefined symbol: core' ;;
        */libqwayland.so) echo 'plugin dependency';;
        */libqxcb.so) echo 'plugin dependency';;
        */libffmpegmediaplugin.so) [ "$MOCK_PLUGIN" = ok ] && echo 'plugin dependency' || echo 'libfoo.so => not found';;
        *) echo 'unexpected diagnostic target'; exit 3;; esac''')
        for path in ('platforms/libqwayland.so', 'platforms/libqxcb.so', 'multimedia/libffmpegmediaplugin.so'):
            dest = self.root / 'plugins' / path
            dest.parent.mkdir(parents=True, exist_ok=True)
            dest.touch()

    def tool(self, name, body):
        path = self.tools / name
        path.write_text('#!/bin/sh\n' + body + '\n')
        path.chmod(0o700)

    def run_preflight(self, expected=0, **overrides):
        env = {'PATH': f'{self.tools}:/usr/bin:/bin', 'FIXTURE': str(self.root),
               'MOCK_VERSION': '6.12.1', 'MOCK_CORE': 'ok', 'MOCK_PLUGIN': 'ok',
               'MOCK_PLUGIN_ROOT': 'known', 'LC_ALL': 'C.UTF-8'} | overrides
        result = subprocess.run(['/bin/sh', str(self.root / 'check-runtime')],
                                env=env, text=True, capture_output=True)
        self.assertEqual(result.returncode, expected, result.stdout + result.stderr)
        return result.stdout + result.stderr

    def test_wayland_backend_success(self):
        out = self.run_preflight(QT_QPA_PLATFORM='wayland', QT_MEDIA_BACKEND='ffmpeg')
        self.assertIn('Plateforme demandée Wayland : fichier et dépendances', out)
        self.assertIn('Multimédia demandé FFmpeg : fichier et dépendances', out)
        self.assertIn('chargement non testé', out)

    def test_missing_or_bad_optional_plugins_advisory(self):
        (self.root / 'plugins/platforms/libqxcb.so').unlink()
        out = self.run_preflight(QT_QPA_PLATFORM='xcb', QT_MEDIA_BACKEND='ffmpeg', MOCK_PLUGIN='bad')
        self.assertIn('Plateforme demandée X11/xcb : plugin non trouvé', out)
        self.assertIn('Multimédia demandé FFmpeg : liaison à vérifier', out)

    def test_unknown_root_and_special_backend_advisory(self):
        out = self.run_preflight(MOCK_PLUGIN_ROOT='unknown', QT_QPA_PLATFORM='wayland', QT_MEDIA_BACKEND='custom')
        self.assertIn('emplacement Qt inconnu', out)
        self.assertIn('backend spécial, non vérifié', out)
        self.assertIn('Aucune vérification de lecture', out)

    def test_unknown_session_and_media_candidates(self):
        out = self.run_preflight()
        self.assertIn('aucune session identifiée', out)
        self.assertIn('FFmpeg (candidat) : fichier et dépendances', out)
        self.assertIn('GStreamer (candidat) : plugin non trouvé', out)

    def test_required_qt_mismatch_remains_fatal(self):
        out = self.run_preflight(expected=1, MOCK_VERSION='6.10.0')
        self.assertIn('Qt 6.10.0 détecté', out)
        self.assertNotIn('Diagnostics facultatifs', out)

    def test_required_link_mismatch_remains_fatal(self):
        out = self.run_preflight(expected=1, MOCK_CORE='bad')
        self.assertIn('bibliothèques manquantes/incompatibles', out)
        self.assertNotIn('Diagnostics facultatifs', out)

    def test_required_qml_missing_remains_fatal(self):
        (self.root / 'qml/QtQuick/Dialogs/qmldir').unlink()
        out = self.run_preflight(expected=1)
        self.assertIn('module QML absent', out)
        self.assertNotIn('Diagnostics facultatifs', out)

if __name__ == '__main__':
    unittest.main()
