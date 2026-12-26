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

# Advisory only: dynamic plugins are resolved at runtime and may use another
# backend. Do not initialize Qt, enumerate hardware or alter launch settings.
# Use known plugin filenames in the configured SDK/system Qt installation only;
# never inspect arbitrary QT_PLUGIN_PATH or execute external helpers.
printf '%s\n' 'Diagnostics facultatifs (aucune garantie graphique/audio) :'
plugins=$("$query" "$flag" QT_INSTALL_PLUGINS 2>/dev/null) || plugins=''
plugin_status() {
    label=$1; relative=$2
    case "$plugins" in /*) ;; *) printf '  %s : emplacement Qt inconnu.\n' "$label"; return;; esac
    candidate="$plugins/$relative"
    if [ ! -r "$candidate" ]; then
        printf '  %s : plugin non trouvé dans le dossier Qt indiqué.\n' "$label"
    elif result=$(ldd -r "$candidate" 2>&1) && ! printf '%s\n' "$result" | grep -Eqi 'not found|undefined symbol|cannot open shared object'; then
        printf '  %s : fichier et dépendances liées détectés (chargement non testé).\n' "$label"
    else
        printf '  %s : liaison à vérifier, plugin non chargé/testé.\n' "$label"
    fi
}
case "${QT_QPA_PLATFORM:-}" in
    xcb) plugin_status 'Plateforme demandée X11/xcb' platforms/libqxcb.so;;
    wayland) plugin_status 'Plateforme demandée Wayland' platforms/libqwayland.so;;
    offscreen) plugin_status 'Plateforme demandée offscreen' platforms/libqoffscreen.so;;
    '')
        if [ -n "${WAYLAND_DISPLAY:-}" ] || [ "${XDG_SESSION_TYPE:-}" = wayland ]; then
            plugin_status 'Plateforme probable Wayland' platforms/libqwayland.so
            plugin_status 'Alternative X11/xcb' platforms/libqxcb.so
        elif [ -n "${DISPLAY:-}" ] || [ "${XDG_SESSION_TYPE:-}" = x11 ]; then
            plugin_status 'Plateforme probable X11/xcb' platforms/libqxcb.so
        else
            printf '%s\n' '  Plateforme graphique : inconnue (aucune session identifiée).'
        fi;;
    *) printf '%s\n' '  Plateforme graphique : sélection spéciale ou multiple, non vérifiée.';;
esac
case "${QT_MEDIA_BACKEND:-}" in
    ffmpeg) plugin_status 'Multimédia demandé FFmpeg' multimedia/libffmpegmediaplugin.so;;
    gstreamer) plugin_status 'Multimédia demandé GStreamer' multimedia/libgstreamermediaplugin.so;;
    '')
        plugin_status 'Multimédia FFmpeg (candidat)' multimedia/libffmpegmediaplugin.so
        plugin_status 'Multimédia GStreamer (candidat)' multimedia/libgstreamermediaplugin.so;;
    *) printf '%s\n' '  Multimédia : backend spécial, non vérifié.';;
esac
for helper in ffmpeg ffprobe curl idevice_id ideviceinfo; do
    if [ -x "/usr/bin/$helper" ]; then
        printf '  %s : présent.\n' "$helper"
    else
        printf '  %s : absent (fonction facultative seulement).\n' "$helper"
    fi
done
printf '%s\n' '  ffmpeg/ffprobe : extraction CD, remux et secours de lecture de métadonnées.' \
    '  curl : recherches MusicBrainz/ListenBrainz sur demande.' \
    '  idevice_id/ideviceinfo : inventaire USB Apple en lecture seule, sur demande.' \
    'Aucune vérification de lecture, périphérique ou chargement de plugin effectuée.'
