# Native ITL recommendations (private development)

The frozen family-test baseline already has local metadata-based one-click
similar-track playlists and a review dialog. The native ITL writer does not
prove a MusicBrainz Recording ID field, so this revision deliberately does
not invent one. On explicitly owned/editable copies only, **Associate MBID**
permits the user to verify the recording manually or choose an exact candidate
from the existing explicit MusicBrainz lookup. The app's private native
recording registry is separate from the ITL and from its read-only, disposable
derived index. It stores stable hashed library/file identities, confirmed public
recording UUIDs, bounded public similarity responses and rate cooldowns only.

- Initial recommendations and one-click generation do not contact any service.
  Local metadata is the fallback; previously consulted public rankings may be
  reused from the private cache. The network action sends only the exact
  confirmed selected recording UUID, not the catalogue, path or listening
  history. Existing MusicBrainz lookup separately discloses the selected
  textual metadata in its confirmation. No user accounts or scrobbling.
- A related track can match an exact UUID only when its identity is available
  in the catalogue or explicitly associated. No guessed recording matches;
  unassociated, unavailable and ambiguous results do not become remote music.
  For native ITL, that means the seed and potential matches normally need
  individually verified associations. There is no bulk tag re-scan in this patch.
- Ownership/stale revision checks gate the association and master playlist edit.
  A separate, private 0700 registry directory and 0600 atomic JSON file bind
  tracks by source/library and persistent ID plus title/artist/album, duration,
  local URI and stat fingerprint. Changed metadata/file identity invalidates the
  association. No audio is opened or altered. Confirmed associations persist
  across normal native playlist revision changes; copying/moving the ITL to a
  different canonical path does not transfer them. Corruption or a busy registry
  fails closed; local suggestions remain available.
- Reviewed associations and local media identity are revalidated at save;
  playlist is an ordinary native ITL playlist in exact review order. Existing
  tracks, IDs, duplicate playlist entries and original source ITL stay intact.
  Native playlist-specific recommendation origin/refresh metadata is not
  written to ITL: native generation remains an ordinary one-shot playlist.
- Synthetic tests: mock online response with three silent FLAC references in
  generated/owned ITL, exact ranked playlist, old A-B-A preserved, same track
  IDs, read-only derived index and source bytes unchanged, registry mode, no
  association from stale revision or different source, cached offline results
  after native edit, invalidated changed media/preview. Tests are not live
  ListenBrainz or MusicBrainz validation, and the integrated actual Qt smoke passed explicit association, consent and native playlist save; frozen family baseline is not modified.
