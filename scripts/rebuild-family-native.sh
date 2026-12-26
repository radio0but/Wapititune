#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Rebuild locally using exact bundled source/locks and public offline registry
# seed. Never installs dependencies, opens music/devices, or publishes.
set -eu
bundle=$(CDPATH= cd -- "$(dirname -- "$0")" && pwd)
fail() { printf '%s\n' "Wapititune : $*" >&2; exit 1; }
case "${1:-}" in
    --check) [ "$#" -eq 1 ] || fail 'Usage : ./rebuild-native --check'; mode=check;;
    --build) [ "$#" -eq 2 ] || fail 'Usage : ./rebuild-native --build NOUVEAU_DOSSIER'; mode=build;;
    *) fail 'Utilisation : ./rebuild-native --check OU ./rebuild-native --build NOUVEAU_DOSSIER';;
esac
[ "$(uname -s)" = Linux ] || fail 'Linux requis.'
[ "$(uname -m)" = x86_64 ] || fail 'Ce paquet source hors ligne est validé seulement pour Linux x86_64.'
if ! command -v cargo >/dev/null 2>&1 && [ -x "$HOME/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin/cargo" ]; then
    PATH="$HOME/.rustup/toolchains/stable-x86_64-unknown-linux-gnu/bin:$PATH"; export PATH
fi
missing=''
for tool in cargo rustc cc c++ pkg-config qmake6 make tar sha256sum; do
    command -v "$tool" >/dev/null 2>&1 || missing="$missing $tool"
done
[ -z "$missing" ] || fail "Outils de développement absents :$missing. Aucune installation automatique."
version=$(rustc --version | awk '{print $2}')
printf '%s\n' "$version" | awk -F. '{exit !($1>1 || ($1==1 && $2>=92))}' || fail "Rust $version détecté ; 1.92 ou ultérieur requis."
qt=$(qmake6 -query QT_VERSION)
case "$qt" in 6.*) ;; *) fail "Qt6 requis ; $qt détecté.";; esac
for module in libxml-2.0 sqlite3 Qt6Core Qt6Gui Qt6Quick Qt6Qml Qt6DBus Qt6Network; do
    pkg-config --exists "$module" || fail "SDK/module de développement absent : $module."
done
qml=$(qmake6 -query QT_INSTALL_QML)
for module in QtQuick QtQuick/Window QtQuick/Controls QtQuick/Layouts QtQuick/Dialogs QtMultimedia QtCore; do
    [ -r "$qml/$module/qmldir" ] || fail "Module QML absent : $module."
done
(cd "$bundle" && sha256sum --quiet -c SHA256SUMS) || fail 'Sommes de contrôle du paquet invalides.'
umask 077
if [ "$mode" = check ]; then
    work=$(mktemp -d /tmp/wapititune-native-check.XXXXXXXX)
else
    [ ! -e "$2" ] || fail 'Choisir un nouveau dossier, jamais un dossier existant.'
    mkdir -- "$2" || fail 'Impossible de créer le nouveau dossier.'
    work=$(CDPATH= cd -- "$2" && pwd)
fi
neutral=$(mktemp -d /tmp/wapititune-cargo-cwd.XXXXXXXX)
if [ "$mode" = check ]; then trap 'rm -rf -- "$neutral" "$work"' EXIT HUP INT TERM; else trap 'rm -rf -- "$neutral"' EXIT HUP INT TERM; fi
tar -xzf "$bundle/source.tar.gz" -C "$work"
source="$work/Wapititune-source"
[ -r "$source/Cargo.lock" ] && [ -r "$source/qt-desktop/Cargo.lock" ] || fail 'Source ou lockfiles manquants.'
CARGO_HOME="$work/cargo-home"; export CARGO_HOME
mkdir -p "$CARGO_HOME/registry/index" "$CARGO_HOME/registry/cache"
cp -R "$bundle/cargo-index/." "$CARGO_HOME/registry/index/"
set -- "$CARGO_HOME/registry/index"/index.crates.io-*
[ "$#" -eq 1 ] && [ -d "$1" ] || fail 'Index hors ligne invalide.'
index=${1##*/}; mkdir "$CARGO_HOME/registry/cache/$index"
cp "$bundle/cargo-sources/"*.crate "$CARGO_HOME/registry/cache/$index/"
export CARGO_NET_OFFLINE=true CARGO_REGISTRIES_CRATES_IO_PROTOCOL=sparse CARGO_BUILD_JOBS=1
export QMAKE=$(command -v qmake6)
unset CARGO_TARGET_DIR RUSTFLAGS CARGO_ENCODED_RUSTFLAGS
if command -v lld >/dev/null 2>&1; then export RUSTFLAGS='-C link-arg=-fuse-ld=lld'; fi
for project in "$source" "$source/qt-desktop"; do
    (cd "$neutral" && cargo tree --manifest-path "$project/Cargo.toml" --offline --locked --edges normal,build >/dev/null) || fail 'Résolution hors ligne impossible. Préserver les sources et lockfiles originaux; voir GUIDE-ESSAI.txt.'
done
printf '%s\n' "Prévol compilation : Rust $version, Qt $qt, SDK présent, dépendances hors ligne résolues (deux lockfiles)."
[ "$mode" = build ] || exit 0
# Keep only one compile job; default native Linux toolchain and existing SDK.
(cd "$neutral" && cargo build --manifest-path "$source/Cargo.toml" --release --offline --locked -j1)
(cd "$neutral" && cargo build --manifest-path "$source/qt-desktop/Cargo.toml" --release --offline --locked -j1)
mkdir "$work/bin"
cp "$source/target/release/rockdock" "$source/qt-desktop/target/release/rockdock-qt" "$work/bin/"
cp "$bundle/Wapititune" "$bundle/check-runtime" "$work/"
printf 'Qt version: %s\n' "$qt" >"$work/RUNTIME.txt"
(cd "$work" && ./Wapititune --check-runtime)
printf '%s\n' "Compilation locale terminée : $work/Wapititune. Premier essai avec une copie ITL, appareils débranchés."
