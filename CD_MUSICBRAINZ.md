# Optional CD metadata lookup (private development)

Official references: [Disc ID calculation](https://musicbrainz.org/doc/Disc_ID_Calculation),
[MusicBrainz API discid lookups](https://musicbrainz.org/doc/MusicBrainz_API#discid).
The guarded libcdio reader already supplies exact first/last logical sector
numbers for every track, with an inclusive last sector. For a conventional
contiguous all-audio CD numbered 1..N, the final end sector plus one supplies
the leadout; 150 frames are added to translate LSN into CD frame offsets. The
standard fixed-width uppercase hexadecimal TOC, SHA-1 and MusicBrainz Base64
produce the official 28-character ID, independently from the rip. SHA-1 is
only used for interoperability of the public identifier, not for security.

- Lookup is explicit and optional. A confirmation displays the exact computed
  disc ID; bare HTTPS queries that ID only; no raw TOC, path, device identifier,
  history, audio, credentials, fuzzy match, CD stub or submission. Shared
  MusicBrainz rate limiter and bounded request/response, no automatic retry.
- Mixed/data, non-contiguous, missing or nonstandard tracks are deliberately
  refused for metadata lookup, because their audio-session leadout may differ
  from the full-disc end. The manual workflow still functions. No invented
  multisession offsets. No physical CD or external query was used for testing.
- Exact release/medium matches only, with a matching disc ID, complete ordered
  track count, valid numbered track positions and title/artist credits. Multiple
  eligible editions remain distinct; country/date/catalog/barcode and the
  selected track list are shown before a second explicit action replaces
  metadata fields. No default edition is chosen, and manual edits and selected
  tracks remain untouched until the user accepts an edition. The genre, physical
  track durations and selected checkboxes are retained. A missing provider year
  retains the manually entered year. Artist credits retain join phrases.
- The provider response cannot override TOC geometry or the existing encoder,
  no-clobber policy, cancellation, physical reinspection, or review token. It
  does not download cover art or music, modify the master/library, or start
  extraction. Existing manual metadata remains editable after application.
- Tested offline against both official published Disc IDs (including the vector
  from the API page), and a mock provider returning multiple releases, invalid
  ordering/count, mismatched disc IDs/offsets, cancellation, mismatched
  confirmation, and offline error. Existing CD tests use original silence.
  The Qt bridge/QML were changed in this isolated source patch; they need the
  integrated native Qt build/smoke. No actual live MusicBrainz response or
  drive compatibility claim.

The integrated Qt mock edition/cancellation/confirmation and synthetic FLAC extraction smoke passed. This is not physical CD testing or live MusicBrainz validation.
