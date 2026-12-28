#!/bin/sh
# SPDX-License-Identifier: AGPL-3.0-only
# Export a local GitHub-release candidate. Never publish or install.
set -eu
test "$#" = 2 || { echo "usage: export-bundle.sh CANDIDATE_DIRECTORY BRANCH" >&2; exit 2; }
cd "$1"
branch=$2
version=$(python3 -c 'import json; print(json.load(open("PROVENANCE.json"))["version"])')
case "$branch" in master|stable|preview) ;; *) echo "Unexpected branch" >&2; exit 2;; esac
app=io.github.radio0but.Wapititune
arch=x86_64
bundle="wapititune-${version}-linux-${arch}.flatpak"
source="wapititune-${version}-source.tar.gz"
test -f "$source" && test -d repo && test ! -e "$bundle" && test ! -e SHA256SUMS.txt
sha256sum --check SHA256SUMS
flatpak build-bundle --arch="$arch" --runtime-repo=https://dl.flathub.org/repo/flathub.flatpakrepo repo "$bundle" "$app" "$branch"
sha256sum "$bundle" "$source" > SHA256SUMS.txt
sha256sum --check SHA256SUMS.txt
echo "Local release candidate only: $bundle"
