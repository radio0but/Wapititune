# Narrow native audiobook writer (12.10.11.2 AAC-LC profile)

## Implemented scope
The local scanner, native initial reference or managed-copy fill, and owned
native reference/copy append can write **only** the explicitly verified
unprotected AAC-LC .m4b profile into the Audiobooks category. It is not
generalized M4B, video, PDF or physical-device sync. Read-only imports and
local playback of existing media remain available according to prior support.

Required:
- Explicit single signed MP4 media kind `stik=2`; suffix alone is not
  sufficient. Metadata contains nonempty title, author (Artist) and album;
  no album artist, composer, disc metadata or pre-existing playcount/rating
  in this deliberately narrow initial shape. Never silently discard
  unverified source category evidence.
- Unprotected AAC Low Complexity, one mono/stereo track, 22.05/32/44.1/48 kHz
  from verified controls; one version-0 edit-list entry with media time
  1024, normal rate 1.0, movie and audio timescales equal to sample rate,
  integer sample accounting; constant 1024-sample frames, single exact audio
  sample description and one self-contained contiguous chunk. Observed LC
  elementary stream description, roll group, sample sizes and chunk offsets
  are checked; no additional tracks/video, encryption, chapters, fragmented
  data, complex edit lists, freeform gapless metadata, unknown atoms/sample
  tables, outside-data references, or unknown layouts.
- Exact structured atom traversal, no signature search. File <= u32::MAX
  bytes, moov <= 32 MiB, no extended/zero-length boxes, bounded atom/sample
  counts, exact container bounds and checked arithmetic, sample count fits
  u32, positive duration, padding <1024. Parser reads metadata only and
  does not read media payload as a data source or decode audio. Source never
  modified. Embedded cover stays in the original file.
- Missing/unsupported data rejects the native batch with a useful message.
  Other explicit nonmusic/ambiguous MP4 kind or M4B suffix-only inputs remain
  metadata-readable but native creation/append is refused. Existing ordinary
  AAC/ALAC M4A path retained. The manual experimental metadata-only JSON
  TrackSpec does not accept the scanner's private book proof.

## Timing and native category

Observed full-record offsets: 80=0x20033, 140=' B4M', 144=0xffff0000,
200=0x01000100, 232=1, 240=priming (1024), 244=edit segment in samples,
256=encoded mdhd duration minus priming minus segment, 260=1, 296=0x100,
476=0x100, 520=channels shifted left 16, 628=8, 736=0. Native millisecond
duration = floor(segment samples × 1000 / sample rate).
Bitrate = floor(sum of compressed stsz sample bytes × 8 × sample rate /
(encoded samples × 1000)), not from overall container size or edited
duration alone. The zero native bitrate is correctly omitted by genuine
iTunes XML in its export.

The existing native graph machinery retains distinct association namespaces
and occurrence IDs/PIDs. Audiobook author/album associations retain the
known ordinary text structure plus 0x2000 at association offset 40, and
append only to master + ordinal 12. Music + Downloaded contain only
verified music. Same author across music and audiobook categories is
unverified, so native creation/append refuses that combination instead of
merging groups. Previously present mislabeled M4B is not silently migrated
when making a mixed library. Metadata operations requiring shared
association rebuild, native repair and static smart-list inference in
mixed audiobook libraries remain unverified and refuse. Ordinary
playlist operations and independent supported track fields remain available.

The source fingerprint (device/inode/size/mtime/ctime) is checked during
the same descriptor-based scan and before/after native publish; path must
stay canonical and regular, no symlink. Managed copy pre-existing
provenance path/identity/SHA checks remain authoritative, with a further
book-source binding check. The app never edits the media. Native
transactions retain previous raw track/ordinary playlist/system occurrence
bytes; a book append additionally verifies all previous album/artist
association bytes remain unchanged. Ownership markers and existing
managed copy rollback semantics remain intact.

## Verified evidence

Genuine offline iTunes for Windows 12.10.11.2, isolated Wine and virtual
display, no actual user library, Apple device, real media, network,
or physical audio. Controlled synthetic silent AAC-LC files:

| PCM rate/channels | Segment samples | Priming | Padding | Native duration ms | Native bitrate |
|---|---:|---:|---:|---:|---:|
| 44.1k stereo | 44100 | 1024 | 956 | 1000 | 2 |
| 22.05k mono | 44100 | 1024 | 956 | 2000 | 0 |
| 48k stereo | 144000 | 1024 | 384 | 3000 | 2 |
| 44.1k mono | 12345 | 1024 | 967 | 279 | 1 |
| 32k stereo | 7001 | 1024 | 167 | 218 | 2 |
| 48k stereo | 6144 | 1024 | 0 | 128 | 3 |
| 44.1k stereo | 1025 | 1024 | 1023 | 23 | 4 |

A no-edit-list negative control with same 6144 input samples generated
native heuristic priming 2112, segment 4704, padding 352 and flags
0x02000003. It is **not** covered. Two suffix-only M4Bs imported with
media kind 0x33 instead of 0x20033 and do not establish audiobook identity.

Three deterministic non-musical noise codec controls (never played)
confirmed realistic bitrate arithmetic independently against genuine
record and XML: 44.1k stereo x103219 samples, 205 padding and 2340ms,
126.635→126 kb/s; 22.05k mono x45678 samples, 402 padding and 2071ms,
48.684→48 kb/s; 48k stereo x77777 samples, 47 padding and 1620ms,
189.234→189 kb/s. Original three noise file hashes unchanged.

The **actual scanner/constructor implementation** (not previous scratch
record synthesis) generated two independent candidates: 4-track mixed
initial and music-only two-track baseline with ordinary A–B–A, followed
by two tagged AAC/M4B audiobook references. Genuine iTunes opened,
exported and re-saved both. Independently compared raw binary and genuine
XML: all exact library/track/ordinary playlist PIDs, Linux URI strings,
names, author/album/year/parts/genre/comments, sizes/durations/rates and
category membership/ordering. Master contains all four; Music and
Downloaded only music; Audiobooks only the two tagged AAC book records.
A–B–A remains in original order and same persistent playlist identity.
Old raw tracks, album/artist associations, ordinary and unrelated system
lists and prior changed-system occurrences byte-identical in the
production append candidate. All eight synthetic input media and three
source/candidate ITL hashes unchanged. Genuine accepted candidates
renumbered numeric track IDs as expected; PIDs persisted.

Rust regression verifies production initial and owned reference/managed
copy append, same-category author reuse, owned first managed fill,
exact metadata, copied bytes, previous ordinary tracks/playlist identity,
source race, fail-closed invalid kind/complex layout/missing author/album,
and unchanged original media/owner/ITL. Optional synthetic oracle files
can be supplied as `WAPITITUNE_BOOK_ORACLE_DIR` for exact controls and
production file-scanning tests; the normal deterministic parser structure
and malformed metadata tests do not depend on real media. The fixtures are
generated locally and not committed proprietary-format binaries.
