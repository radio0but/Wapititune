# Experimental ITL master storage — design gates

RockDock currently uses a durable SQLite catalog. The long-term goal is to
use ITL as the authoritative library, with a derived, disposable index (or
Rust in-memory index) for fast queries. Existing catalogs are not migrated
or removed until the new design passes compatibility and recovery gates.

## Writer feasibility, 25 December 2026

The vendored MIT itl-rs library implements serialization of a parsed ITL.
The laboratory-only example `cargo run --example itl_writer_probe -- COPY.itl NEW_DIRECTORY [PLAYLIST_ORDINAL]`
opens a regular copied ITL read-only and writes exclusive new output files.
For genuine iTunes 12.10.11.2 copies, comparison through the current
read-only parser preserved the projected metadata of 19 tracks, 16 playlists,
persistent IDs, playlist membership/order and library ID on serialization.
Appending one existing track to an ordinary A–B–A playlist retained the
ordered duplicate and all unrelated projected records. A real empty ITL
(14 built-in lists) also round-tripped. Source bytes were unchanged.
Independent verification of the **first generic writer** failed:
genuine iTunes 12.10.11.2 in a fresh offline Wine clone renamed its copied
output as damaged and displayed an empty library. The damaged file hash
matched the generated test output. The unchanged source bytes remained
intact. A no-op recompression of identical metadata then opened correctly,
so the mismatch was in edited record structure rather than compression.

Observed genuine ordinary playlist records in 12.10.11.2 use a 3500-byte
miph header, total record length at offset 8, occurrence count at offset 16
and 84-byte mtph references with unique numeric and persistent occurrence
identities. The generic writer used a different count slot and 28-byte
reference format. The corrected experimental Rust example is version-
and shape-gated, rejects collisions and unrecognized layouts, and writes
only a new file. It does not expose the operation in the application.

**Independent success, limited to one playlist append:** the corrected
Rust-generated ITL opened in genuine iTunes 12.10.11.2, showing the
four-track A–B–A–C playlist with its repeated member. Native iTunes
File → Library → Export Library produced a new XML file. Comparison with
the original genuine iTunes XML confirmed:

- 19/19 track entries and track persistent IDs, exact library persistent ID;
- 12/12 exported playlist persistent IDs (the ITL itself contained 16,
  including additional system lists);
- explicit edited playlist membership in exact numeric order [73,75,73,77];
  all unrelated exported playlist membership unchanged;
- the two ordinary numeric playlist IDs in iTunes' export were recomputed
  (persistent IDs remain stable); exported Normalization values differed
  for 19 tracks. Exact preservation of every field is therefore not claimed.

The original ITL and the corrected laboratory-generated copy's projected metadata were identical outside
the explicit append according to our own parser's projection. An isolated
synthetic regression independently checks record lengths, occurrence IDs,
count, order, duplicates, unknown format rejection, collision rejection and
source-byte preservation. This is not production ITL creation, broad
format support or a device-sync test. Do not open experimental output in
a real library. Keep the original and backups.

## Independent constructor exploration, 26 December 2026

A genuine isolated iTunes instance imported two fabricated silent files,
producing native zero/one/two-track record-graph references. The one-track
library had one album/artist and 14 built-in playlists; the two-track
library retained one album/artist. No source media was copied into this
repository. An entirely synthesized two-track ITL (new library, album,
artist, track, playlist and occurrence persistent identities, A–B–A)
was accepted by our parser but **rejected as damaged by genuine iTunes**.
A minimal synthetic empty envelope passed the parser but genuine iTunes
also rejected it as damaged, confirming the independent constructor
failure precedes track insertion. Mandatory system playlist/ancillary-record
semantics require further tests; do not take parser self-consistency as
proof of Apple interoperability.

A separate identity-control copy was derived from the genuine two-track
synthetic reference, replacing all 25 known persistent identities with
new unique ones while preserving its opaque required record graph.
True iTunes accepted the resulting library, displayed both silent-track
metadata records, and saved its own newly created one-item playlist,
preserving the new library identity and producing 15 ITL playlists.
Wapititune read that saved binary, appended the other track using the
version-gated Rust laboratory function, and true iTunes reopened the
result showing both tracks in order A, B. This is a genuine two-way
playlist-edit cycle on the **seed-derived** laboratory control, not a
clean constructor or permission to use/distribute a genuine seed.
No seed/reference file is shipped.

Two controlled empty-library bisections then succeeded independently:
replacing only native section 12 (synthesized mhgh library-info fields)
or only native section 21 (empty synthesized auxiliary list) was accepted
by genuine iTunes. This narrows the clean-constructor failure to
other sections/header/default system-playlist structure or their
cross-references. It does not prove that replacing both together works.

Priority shifted to practical direct reading of a real existing ITL.
Wapititune now offers a private read-only hash-keyed derived index for
opening source ITL files/folders without scanning music. A genuine 19-track
and synthetic 40k input opened in native Qt with successful A–B–A playlist
selection and read-only mutation guards, source SHA unchanged. Cached
reopening is based on the source hash and explicit mapping, not a stale
standalone catalog. The current native writer remains laboratory-only.

Further narrow laboratory progress: genuine iTunes accepted a variable-
length synthetic existing-track title/path rewrite and, separately, a new
third synthetic track inserted into a genuine two-track reference graph.
Earlier attempts incorrectly zeroed mhoh metadata intern identifiers;
preserving the native header tail, using the existing artist/album/kind
intern IDs and assigning a new title intern ID (3) resolved the rejection.
Genuine iTunes Songs displayed all three tracks with their expected
metadata/durations. This is not yet integrated into a production writer,
nor does it constitute a fully independent library constructor.

## Library location and hierarchy

For a newly created native library, propose `XDG_MUSIC_DIR/Wapititune`
using the actual localized user-dirs value, with management files only
unless the user explicitly chooses media copying. Reference already
existing media in place (including separately used media stores) by
default. Existing iTunes folders on local/external/mounted drives should
open in their existing location. Keep ITL, optional XML, Album Artwork,
Previous iTunes Libraries, Extras/Genius and preference/state records
distinct from optional iTunes Media/iTunes Music and its artist/album/
track hierarchy. Playlists are logical ITL data, not filesystem folders;
do not move, duplicate or erase source media. Unknown files/cache formats
must be preserved, not rewritten. Symlinks and ambiguous candidate ITLs
require explicit resolution. The read-only hierarchy inspector and
localized default-path proposal work on fabricated and genuine isolated
folder structures. They do not create/load a production ITL.

Interoperability gate: independently create a Wapititune ITL, open it in
genuine iTunes, edit and save the playlist/metadata there, reopen in
Wapititune, edit again, and repeat with real binary and XML comparisons.
Check persistent identities, occurrences, order, path mapping, opaque
records and rollback/crash behavior in all supported versions. Unknown
versions remain fail-closed. The successful narrow append experiment is
not yet this complete two-way gate.

## Native media capabilities versus interoperability

Wapititune should support Linux-native audio formats beyond iTunes
(e.g. FLAC, Ogg Vorbis/Opus, ALAC, MP3/AAC, WAV, and other tested formats).
Future dedicated passes should cover video/container/codec and book/
audiobook workflows, with explicit capability matrices. A playable native
Linux format is not necessarily importable or playable in legacy iTunes
or a specific Apple device. Preserve original paths and unsupported
references, mark them clearly, and never silently transcode, omit, copy,
rename or delete media to force compatibility. If an explicit derivative
conversion is ever requested, preserve the original and validate the
target codec/device before use. ITL metadata interoperability, native
local playback, and physical-device sync are three separate acceptance
gates.

## FLAC reference experiment (not codec support)

An independent fabricated silent FLAC was used in the isolated iTunes
12.10.11.2 test. Adding a third fully reconstructed FLAC track record
passed our parser but genuine iTunes rejected that ITL as damaged.
Matched full-record replacement trials with both MP3 and FLAC also
failed, so those failures cannot be attributed specifically to FLAC.

A much narrower exact-length edit preserved the original record shape,
all IDs/counts and playlist graph. Genuine iTunes accepted both an MP3
filename-only control and a FLAC variant containing the real fabricated
FLAC path and FLAC kind/four-character metadata. Both tracks remained
visible, and native iTunes Export Library retained the FLAC URI and
`Kind=FLAC audio file`. However the unchanged second MP3's XML Kind was
also reported as FLAC despite retaining its MP3 URI. This exposes a
shared type/kind mapping or other metadata coupling still to resolve.
The minimal experiment does not prove a valid mixed-format constructor,
complete metadata fidelity, FLAC decoding/playback or Apple-device sync;
no audio playback was attempted. All files were disposable laboratory
copies. Preserve unsupported references and media untouched; production
writing remains disabled.

Native mixed-media follow-up: genuine iTunes-created MP3, AAC and ALAC
records use distinct interned Kind identifiers in the subtype-6 mhoh
record's 24-byte common header, at offset 16: 1 for both MP3s, 2 for
AAC, 3 for ALAC. This explains why the earlier FLAC experiment reused
the MP3 kind identifier and mislabeled an unrelated MP3 on re-export.
Changing the separate mith offset80 candidate alone did not resolve
it (AAC stayed correct; MP3 remained mislabeled). Independently assigning
a fresh valid FLAC kind identity is a future bounded test; do not infer
decoder support. The father workflow does not depend on legacy iTunes
decoding FLAC; focus direct metadata opening and separately support
native Linux playback.

## Design and release gates

1. Clean constructor: implement a tested version-specific record graph
   without redistributing any Apple-generated seed library or repeating its
   persistent identity. Generate fresh IDs, maintain cross-references and
   version-dependent envelopes, preserve unsupported data when editing.
2. Validate output in genuine legacy iTunes on disposable data: read, edit,
   open, export XML and compare tracks, playlist IDs/order/duplicates, folder
   structure, smart rules, artwork, ratings and play counts. Include malformed,
   large, empty and Unicode cases. A known timezone discrepancy in the reader
   remains unresolved. Compare independently, not only with the same parser.
3. Build the index from an ITL fingerprint. Prefer a shared in-memory index
   with stable handles; any optional cache must be disposable. Current
   connection-per-operation SQLite code needs deliberate refactoring, not
   simply changing the database path to ':memory:'.
4. Atomic saves with same-filesystem exclusive staging, verification, backup,
   crash recovery and explicit concurrency/version checks; no in-place
   write until the data-loss tests pass. No writes to the source collection.
5. Keep original Windows source URIs and apply explicit local path mappings
   to mounted media. Default to references; never duplicate or move a media
   collection without an explicit user choice.
6. Apple-device writes remain a separate, unverified release gate. A readable
   ITL does not establish USB sync compatibility, and no device should be
   erased or re-paired to prove it.

No production in-place binary ITL writer is exposed. An explicit experimental
new-file constructor is now exposed in the CLI and native Qt fresh-library
chooser; all resulting ITLs are read-only in the GUI.


## Independent construction: bounded success

The clean 12.10.11.2 constructor now synthesizes the entire record graph,
including envelope flags, library info, master/system playlists, independent
track/artist/album identities, and ordered ordinary playlist occurrences.
No native library seed, music file, or proprietary application code is embedded.
A genuine independent empty file opened and saved through iTunes; the subsequent
two-track Rust-generated candidate opened and independently exported exact
library/track/playlist persistent IDs, both external source locations and A–B–A
playlist. The management folder was explicitly separate from the media root.

The first mixed-format control lost AAC/ALAC during genuine iTunes re-export.
A correction based on observed native MP4-specific record flags preserved
all five MP3/AAC/ALAC/FLAC records, kinds, locations and six occurrences.
A second mixed control preserved all five MP3/WAV/AIFF/Ogg Vorbis/Opus records,
kinds and six occurrences. These are metadata reference tests, not audio
decoding or syncing tests. Scanner distinguishes MP4 AAC/ALAC using Lofty in
one metadata pass; unknown MP4 codecs and unvalidated containers are refused.

The native Qt OOBE workflow scanned eight generated silent fixtures, recognized
all eight, created a new ITL, and opened the direct read-only view. SHA-256
of all eight source files was unchanged. Bit depth/channel metadata was
reported as not represented, and no full metadata fidelity claim is made.
A separate fabricated 40,000-track constructor/read-back benchmark completed
in 6.614 seconds (debug, no media scan): 3,643,449 bytes, 4,000 albums, 200
artists and 15 playlists. Genuine large-library iTunes acceptance is not
yet measured; no actual personal collection or hardware was accessed.

Remaining gates: broader metadata fields including rating/play-count/date
semantics, independent native edit/save/reopen on the new graph across
formats, large actual iTunes and historic ITL, crash recovery and backups,
no-copy migration and full bidirectional device acceptance. The current
explicit experimental file cannot replace the user's old master automatically.


## Default first-run library

Normal fresh startup resolves XDG Music (including localized names), creates
the Wapititune management directory and new empty independent ITL, and opens
it directly. An existing default is opened, not overwritten. The first import
is limited to the identified empty Wapititune candidate; a marker binds the
empty file hash and persistent ID. A generated populated candidate gets the
same library ID. The Linux atomic exchange retains the displaced empty ITL
as a separate hidden backup. Cancellation before exchange preserves the empty
library, and a changed/non-owned file is refused. An unknown or ambiguous
failure preserves files rather than silently deleting a potential original.
The ordinary populated ITL remains read-only; this is not general in-place
binary writing.

Verified using actual Qt entry point with a completely isolated HOME,
localized XDG Musique and eight fabricated silent media files inside that
directory: first startup created the empty ITL; the initial import left
all eight media SHA-256 hashes unchanged; 0-track original and 8-track
result have exactly the same library PID and are both independently readable.
No physical desktop or real media collection was used. The genuine isolated
iTunes Shift-launch attempt displayed its normal library (the modifier did
not take effect under Wine); alternate chooser visual equivalence is not
claimed.


## Shared native string tables and bounded repair

A real-size acceptance test exposed a flaw missed by the single-artist,
single-album controls. Track Artist/Album/Album Artist/Composer textual
values were correct in the reader, but genuine iTunes indexed the same
strings via shared cross-section integer intern tables. Earlier constructor
assigned independent IDs by subtype. A native multi-artist fixture showed
Track Artist (0x4), Album Artist (0x1b), Composer (0xc), Album Item Artist
(0x12d/0x12e), Artist Name (0x190) sharing a string namespace; Track Album
(0x3) and Album Item Name (0x12c) share another. Native artist association
references select the effective album artist, falling back to track artist
when unset; explicit album artists add the second album association field.

The corrected graph and raw new-copy repair were independently tested with
24 generated silent tracks, deliberately shuffled insertions, multiple
artists/album artists, homonymous albums, Unicode, composer/comment/rating/
play count and six ordered playlist occurrences. Genuine iTunes XML
matched all 24 track persistent IDs, 17 checked fields, library persistent
ID and playlist persistent ID/order. The repair verified the entire
projected Tracks/Playlists unchanged and left source bytes untouched,
including a flawed candidate built by the older constructor.

A separately authorized 32,755-track ITL was repaired in 9.911 s without
rescanning or playing any media. All projected tracks and 14 internal
playlists, library and track/playlist persistent IDs, and original file SHA
were preserved. 66,526 intern values and 758 artist references were
surgically corrected; 1,354 album-artist association fields added. Effective
artist associations changed from 2,905 to 2,623, preserving existing
reusable artist record PIDs and creating only necessary associations.
Genuine iTunes was opened in an offline isolated environment with media
paths inaccessible; a 49 MB XML export independently matched all 32,755
track PIDs and source paths exactly. All checked core and numeric metadata
fields matched. Native XML changed 55 comments by whitespace normalization,
truncated 14 after whitespace normalization, and replaced invalid XML
control characters in 5 with spaces. Original comments remain intact in
the binary candidate. Exported Date Added differs by +18,000 seconds in
this Wine timezone (a previously observed native-reader/export disparity);
no arbitrary timestamp rewrite was applied. All 11 exported internal
playlist persistent IDs and ordered memberships matched. iTunes omits
three empty internal media categories. No personal files, media, XML,
screenshots, paths or detailed raw records are distributed. This bounded
new-copy repair does not authorize in-place writing or physical syncing.

## Owned independent native ITL editing (experimental, 12.10.11.2)

The direct index remains disposable and read-only. Native editing is
available only when an independently generated ITL has a versioned
ownership marker matching its library persistent ID and exact SHA-256,
created upon verified initial folder fill or when a user explicitly
creates a **new** editing copy. Existing/family/externally changed files
remain read-only. Fresh empty default libraries continue to allow initial
folder fill; the marker is created for the populated result. The editor
validates each graph's known sections, shared string intern namespaces,
album/artist associations, system playlists, track IDs and persistent IDs.
It rejects unsupported layouts, arbitrary smart/system playlist edits and
unknown fields rather than rewriting an arbitrary historical library.

Supported edits: ordinary playlists create, rename, delete, append,
remove and reorder individual occurrences (including deliberate duplicate
tracks). Occurrence positions are checked against the previous exact
membership; existing occurrence records and PIDs survive moves. Metadata:
title, artist, album, album artist, genre, composer, comments, rating,
play count, year, track/disc numbers and counts. Album and effective
artist associations are rebuilt only when required, retaining existing
matching association IDs/PIDs and all unmodified sections. Unsupported
metadata, arbitrary smart playlists, folder deletion, artwork and physical-media writing
are not silently emulated by the binary writer. Local recommendations can
be materialized as an ordinary ITL playlist from reviewed local suggestions
or opt-in available ListenBrainz results; refreshing the recommendation
source/limit after reopening an ITL is not yet implemented. Native sync
is still blocked.

Each edit checks the exact prior hash and marker, validates the new
projection against the requested fields/memberships, writes a same-folder
exclusive stage, syncs it, and exchanges it atomically using Linux
renameat2 RENAME_EXCHANGE. The previous ITL and marker are retained under
unique backup names. Missing/invalid markers, stale hashes and unknown
layouts fail closed. A crash between the file and marker exchanges may
leave a valid candidate whose marker does not match; it remains
read-only, with the previous bytes preserved. This is not unrestricted
multi-application concurrent editing or automatic crash recovery.

### Native playlist folders (version-gated experimental transaction)

The owned independent 12.10.11.2 representation supports create folder,
rename folder, move an existing ordinary playlist or folder into/out of an
existing folder, and nested hierarchy. Deleting a folder and arbitrary/live native smart
rules remain refused; external or historic ITL remains read-only. The
parent PID and exact previous revision are checked; unknown parent, cycle,
excess depth/aggregate size and inconsistent child criteria fail closed.
A folder is not an ordinary playlist: the observed 112-byte information
record and SLst child-PID criteria represent the direct child set, with
an aggregate unique union of their track IDs. Existing aggregate occurrence
IDs/order are retained where possible; ordinary duplicate occurrences and
all existing track/library/playlist IDs stay intact. Parent must precede
child in file order; a controlled initial negative iTunes test flattened
an ordinary child despite correct parent PID. The corrected stable
preorder preserved unrelated sibling order and restored nesting.

Genuine iTunes 12.10.11.2 synthetic-only oracle: created empty folder,
added one and then two ordinary playlists (including A–B–A), created a
nested folder, moved one playlist back to root, and verified the native
folder mirror and child/aggregate representation in genuine ITLs/XML.
Two independently generated corrected candidates then opened in genuine
iTunes and exported exact library/track/playlist persistent IDs, names,
folder flags, parents and ordered ordinary occurrences: nested B→Two,
One either root or inside A. Folder A had B,C then B,C,A after One moved
back in, while B retained B,C; both folder unions and all ordinary
occurrences matched. This is a controlled 3-track, 2-playlist experiment,
not proof of arbitrary Apple-authored structures or physical device sync.
The native JSON transaction API is also connected to Qt folder create,
rename and move dialogs. The native dialog binds PID, previous parent
and name to the current read-only index, hides self/descendant targets,
and selects ordinary playlists by PID after commit; source revision,
marker and cycle checks still run in the engine. The GUI smoke recipe
`python3 qt-desktop/tests/native_itl_folders.py` creates silent fixtures
and exercises dialog clicks, nested move-in/out, rename, cycle refusal,
backup count and an unmarked historical copy; run with built integrated
CLI/Qt binaries in a restricted offscreen namespace. The actual integrated Qt smoke passed all seven guarded transactions, historical-copy refusal and unchanged media.

### Genuine iTunes oracle

A 24-track disposable synthetic silent library had five operations:
create a transient three-occurrence list, rename an existing six-occurrence
list, reorder its six exact occurrence positions with a repeated track,
edit one track's title/artist/album artist/album/composer/genre/comment/
rating/play count/year/track number/count/disc number/count, then remove
the transient playlist. Wapititune's independently parsed read-back and
genuine legacy iTunes **12.10.11.2** exported XML had 24/24 matching
track persistent IDs and identical library persistent ID. All 20 checked
track fields (title, artist, album, album artist, genre, composer, comment,
kind, size, duration, year, track number/count, disc number/count,
play count, rating, bitrate, sample rate and location) matched exactly.
The renamed list's persistent ID and all six ordered/repeated occurrences
matched exactly, the removed list was absent, and all 12 common playlists
matched. Three empty internal system categories were omitted by iTunes'
XML as observed in prior native references. Original synthetic source
bytes and previous revision backups were verified. This proves that
specific generated 12.10.11.2 representation, not arbitrary historical
versions, Apple hardware synchronization, Apple decoding, or all
unimplemented metadata fields. No personal media was accessed or played.

Native Qt runtime smoke (`ROCKDOCK_QT_CAPTURE_MODE=native-itl-edit` on
six local synthetic silent files): create an explicit editable copy,
create a playlist, append A/B/A/C, move and remove one exact repeated
occurrence, rename while retaining playlist PID, update title/artist/album/
rating, remove the test list, and create a six-track local recommendation
playlist. The actual Qt launcher completed successfully with every
original media and library SHA-256 unchanged. The derived index is
read-only; the new list persists in the binary ITL. No physical playback,
online recommendation request or actual device connection was performed.

### Owned ITL warm-open optimization

An owned ITL was being decompressed/projected twice solely to decide
whether to enable editing, after the disposable index had already read
and hashed the actual source. The UI capability hint now compares the
small bounded owner marker to the freshly read source SHA and library
persistent ID. Every actual editing transaction still re-reads and validates
the source, ownership marker, expected hash, complete projected graph and
requested changes; the capability hint never authorizes a write.

Actual native Qt first-populated-frame warm-cache A/B with the same
40,000-track fabricated independent owned ITL, identical derived index key
and file SHA-256: before 4,383.88 / 4,590.66 / 4,410.95 ms (median
4,410.95 ms); after 524.37 / 1,127.43 / 1,557.91 ms (median 1,127.43 ms).
These are initialization-to-first-frame debug measurements, about 74.4%
lower median with variability in the after samples. No physical audio,
media scan or cold-disk claim. Both source and owned ITL SHA-256 unchanged.
The index remains disposable/read-only. Native playlist edits also read
only their selected playlist projection rather than exporting the full
40,000-track cache to discover its previous membership.

## Owned native organized-copy append (separate external media root)

Managed copy supports explicit later file/folder/drop operations in an
owned native library and the first fill of an exact owned empty candidate. An explicit confirm precedes any copy; reference and cancel
remain available, and the current saved copy preference is not silently
changed. The selected media root must be outside the recorded management
URI. A controlled genuine iTunes experiment opened an in-management-root
copy but relocated its URI; that candidate was rejected. A sibling external
root then passed a genuine native iTunes 12.10.11.2 re-export: all four track
PIDs, twenty normalized fields, two copied and two ordinary absolute paths,
and repeated playlist order matched. This is synthetic music only.

For the first fill, the exact initial empty authority is preserved until the
verified transaction commits; backup contains the original empty ITL and
marker, and no remembered preference is changed when cancelled. For later
append, the owner marker upgrades from schema1 to schema2 with a private immutable
content-addressed ledger. Each copied item's original/copy path, size, digest
and persistent identity are bound to the verified new native graph, never
automatically adopted from a naked historical ITL. Original source bytes
remain unchanged. Exact staged-copy verification, no-clobber publication,
backup of previous master/marker, duplicate no-op and safe cancellation are
tested. Any uncertain commit or externally replaced staging retains recovery
files; unknown files are never recursively removed. Subsequent folder
create/move with duplicate playlist entries and reference append preserve the
ledger. Physical embedded artwork edit of a ledger-bound managed copy is
refused pending an atomic media+provenance transaction; artwork display and
ordinary referenced-file explicit artwork are unaffected.

### First organized-copy fill and explicit reference alternative

The first fill uses the exact Wapititune-owned empty bytes/PID/hash, real
parent and empty owner marker as the sole authority. It does not issue a
populated editable marker before the verified media/ITL transaction.
External-root preflight, private progressive preview, checksum verification,
rollback/uncertain-result preservation and immutable content-addressed ledger
are shared with managed append. Genuine isolated iTunes 12.10.11.2 opened
and exported the same empty-origin library PID, three track PIDs, twenty
fields, two exact copied and one reference absolute path and A–B–A order.
Actual Qt 12 synthetic sessions verified choice, invalid nested destination,
confirmation cancellation and Remember only upon successful commit.

For static smart-list creation, see [the narrow genuine oracle](SMART_ITL_ORACLE.md).
Only verified fixed ASCII genre equality or year-greater-than rules with
explicit frozen membership are enabled; not a general live smart evaluator.
