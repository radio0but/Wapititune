#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Install a previously built application into a package's staging prefix.
set -eu
prefix=${1:-/usr}
dest=${DESTDIR:-}
root=$(CDPATH= cd -- "$(dirname -- "$0")/.." && pwd)
cd "$root"
install -Dm755 target/release/rockdock "$dest$prefix/bin/rockdock"
install -Dm755 qt-desktop/target/release/rockdock-qt "$dest$prefix/bin/rockdock-qt"
install -Dm755 scripts/wapititune-assistant.py "$dest$prefix/bin/wapititune-assistant"
install -Dm644 qt-desktop/assets/io.github.radio0but.Wapititune.desktop "$dest$prefix/share/applications/io.github.radio0but.Wapititune.desktop"
install -Dm644 qt-desktop/assets/wapititune.svg "$dest$prefix/share/icons/hicolor/scalable/apps/io.github.radio0but.Wapititune.svg"
install -Dm644 packaging/flatpak/io.github.radio0but.Wapititune.metainfo.xml "$dest$prefix/share/metainfo/io.github.radio0but.Wapititune.metainfo.xml"
install -Dm644 LICENSE "$dest$prefix/share/licenses/wapititune/LICENSE"
install -Dm644 vendor/itl-rs/LICENSE "$dest$prefix/share/licenses/wapititune/itl-rs-LICENSE"
install -Dm644 README.md "$dest$prefix/share/doc/wapititune/README.md"
# Include the actual vendored crates' notices for packaged source builds.
if [ -d cargo-vendor ]; then
    find cargo-vendor -mindepth 2 -maxdepth 2 -type f \( -iname 'license*' -o -iname 'copying*' -o -iname 'notice*' -o -iname 'copyright*' -o -iname 'unlicense*' \) -print | while IFS= read -r file; do
        install -Dm644 "$file" "$dest$prefix/share/licenses/wapititune/crates/${file#cargo-vendor/}"
    done
fi
