# Independent release checklist / Liste de vérification

WapitiTune distribution is through the project's GitHub Releases initially,
not a Flathub application listing. The Qt/Rust application, translated UI,
and package recipes were developed with OpenAI assistance under Marc-André
Legault's direction. Keep that attribution visible.

## Before publishing / Avant publication

- [ ] Freeze one exact Git commit, review the source archive, and keep the
  version identical in both Cargo manifests and AppStream metadata.
- [ ] Verify full Rust tests and Qt smoke tests, including native ITL order,
  protected originals, read-only historical libraries, playback and playlists.
- [ ] Verify French and English interface with the real application, including
  safety confirmations and errors. Review untranslated text separately.
- [ ] Build the version in the KDE SDK with a checksum-pinned offline source
  manifest. Check the Platform runtime (not only SDK) and the packaged app.
- [ ] Test installation of the bundle with an isolated synthetic collection;
  check removal/upgrade without disturbing the existing native app.
- [ ] Export the single-file `.flatpak` and exact corresponding source archive,
  generate the SHA256SUMS.txt file and verify them. If a signed remote is later
  published, the publisher must control the signing key.
- [ ] Add only tested native packages; an AUR source recipe is not an Arch
  binary, and a CachyOS build does not establish compatibility with all Arch
  systems. No claim about untested Debian/Fedora/openSUSE architectures.
- [ ] Review release notes and screenshots with a synthetic collection, no
  personal music, paths, API credentials or user chat content.
- [ ] Apple-device synchronization is not available yet. ChatGPT integration
  is optional and experimental; no account details or collection files are
  transferred automatically.
- [ ] Owner reviews the release package and public communication before the
  initial release; no tags, uploads or third-party submissions before that.
- [ ] Once the release is published, consider asking the ArtCraft maintainers
  whether they accept WapitiTune as a community app under its existing name.
  Their approval is required; no branding or repository namespace impersonation.

## Installation (candidate instructions)

For an x86_64 Linux distribution with Flatpak installed, use the versioned
`.flatpak` from this project's GitHub release. The KDE runtime is obtained
from its normal runtime repository. Verify SHA256SUMS.txt first. Install and
launch without administrator privileges using Flatpak's user installation.
The project's standalone bundle is not listed on Flathub.

Pour une distribution Linux x86_64 avec Flatpak, télécharger le paquet
`.flatpak` de la version publiée sur GitHub. Vérifier SHA256SUMS.txt avant
l’installation; le runtime KDE provient de son dépôt normal. Installer dans
l’espace utilisateur. Le paquet autonome du projet n’est pas référencé sur
Flathub.
