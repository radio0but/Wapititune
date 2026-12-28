# Wapititune distribution / Distribution Wapititune

Flathub is the preferred distribution channel. The package must be compiled in
the matching KDE SDK (not a binary taken from the developer's host), with both
Cargo lockfiles and SHA-256-pinned registry archives. The native packages remain
separate follow-up work.

## Local preview — not a published release

Choose a clean committed revision. From the checkout:

    python3 packaging/flatpak/prepare.py /path/to/new/candidate-directory
    cd /path/to/new/candidate-directory
    flatpak-builder --user --repo=repo build io.github.radio0but.Wapititune.json

Use the matching runtime `org.kde.Platform//6.12`, SDK `org.kde.Sdk//6.12`,
and Rust SDK extension `org.freedesktop.Sdk.Extension.rust-stable//26.08`.
Do not install the application over the user's current setup until approved.
Flatpak Builder uses pinned crates and an offline Cargo configuration. Regenerate
`cargo-sources.json` with `python3 packaging/flatpak/generate-sources.py`
after updating either lockfile.

The public manifest is a draft pointing at the exact future GitHub release
archive. Do not submit it to Flathub until the archive is reachable and its
hash matches, all Flathub checks pass, the English and French UI is complete,
and representative screenshots of synthetic, rights-cleared content are
published at immutable URLs. The application is independent of Apple;
Apple-device synchronization is not available yet.

## Sandbox scope

The music library needs direct filesystem access because existing native ITL
references must preserve their paths. The default access is limited to the
XDG Music directory and usual removable/mounted-media locations. Arbitrary
library roots outside these need a user-approved per-directory override
(or a portal-selected file where sufficient). Do not grant full host/home
access. Network access supports opt-in discovery and ChatGPT requests;
the local assistant uses the app's private runtime socket, not a public
network listener. Audio and GPU access enable playback and visualization.
The initial sandbox does not request physical USB or optical-drive access;
verify helper availability and label unsupported physical actions in the UI.
No Apple-device write support is advertised.

## Internationalisation

All applications must use separate translatable UI strings, detect the
system locale by default, preserve French and English, and keep stable
internal data/command keys independent of translated labels. The desktop
application, its metainfo, screenshots and public user documentation require
review in both languages before a Flathub submission.

## Other package managers

After the Flatpak is proven, prepare AUR PKGBUILD and .SRCINFO from the same
source archive and hash, then distribution-native Debian/Ubuntu, Fedora/openSUSE
and portable packages. AUR and Flathub submissions require maintainer accounts
and their own approvals. No unsigned package should pretend to belong to a
distribution's official repository.
