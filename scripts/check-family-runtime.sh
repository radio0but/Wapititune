#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# No package installation, display, device access or library opening.
set -eu
here=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
fail() { printf '%s\n' "Wapititune: $*" >&2; exit 1; }
[ "$(uname -m)" = x86_64 ] || fail 'ce paquet nécessite Linux x86_64.'
[ "$(uname -s)" = Linux ] || fail 'Linux requis.'
command -v ldd >/dev/null || fail 'ldd introuvable.'
for name in rockdock rockdock-qt; do
    result=$(ldd -r "$here/bin/$name" 2>&1) || fail "$name: $result"
    if printf '%s\n' "$result" | grep -Eqi 'not found|undefined symbol|cannot open shared object'; then
        printf '%s\n' "$result" >&2; fail "bibliothèques manquantes/incompatibles ($name)."
    fi
done
query=''
for tool in qmake6 qtpaths6 /usr/lib/qt6/bin/qtpaths6 /usr/lib/qt6/bin/qtpaths; do
    if command -v "$tool" >/dev/null 2>&1; then query=$tool; break; fi
done
if [ -z "$query" ]; then fail 'outil de consultation Qt introuvable; version et modules QML non vérifiés.'; fi
case "$query" in *qmake*) flag=-query;; *) flag=--query;; esac
built=$(sed -n 's/^Qt version: //p' "$here/RUNTIME.txt")
actual=$("$query" "$flag" QT_VERSION)
[ "$actual" = "$built" ] || fail "Qt $actual détecté, Qt $built requis pour ce paquet (ABI privées). Recompiler pour cette version, ne pas forcer une mise à jour."
qml=$("$query" "$flag" QT_INSTALL_QML)
for module in QtQuick QtQuick/Window QtQuick/Controls QtQuick/Layouts QtQuick/Dialogs QtMultimedia QtCore; do
    [ -r "$qml/$module/qmldir" ] || fail "module QML absent: $module"
done
printf '%s\n' "Prévol réussi : x86_64, Qt $actual, bibliothèques et modules QML présents. La compatibilité graphique et matérielle reste à tester."
