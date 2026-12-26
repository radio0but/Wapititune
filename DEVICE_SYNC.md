# Wapititune — native Apple device management and compatibility

## Non-negotiable acceptance target

RockDock aims to migrate long-lived iTunes libraries with tens of thousands
of tracks and eventually replace the need for an iTunes Legacy VM without
changing users' native Apple Music/iPod interface. **No companion application,
alternative music player or cloud-service requirement.** Initial priority
is the last iPod touch generation (not the classic wheel model). Apple's
[iPod identification guide](https://support.apple.com/en-us/103823) and
[iOS 15 iPod touch guide](https://support.apple.com/en-ca/guide/ipod-touch/iphdd4353af4/15.0/ios/15.0)
indicate iPod touch 7th generation and iOS 15.x as a target, not an established
compatibility result. iPad and iPhone model/firmware combinations must be
tested separately. Older classic wheel models are secondary.

## Evidence and limitations (upstream documentation, checked 2026-12-25)

| Component | What its upstream documents | What remains to prove |
|---|---|---|
| [itl-rs](https://github.com/quinnjr/itl-rs) | Rust reader/writer for proprietary binary ITL. Describes track IDs, playlist order, persistent library ID, compression and file envelope. MIT. | A library continuously maintained since 2008 may have been upgraded many times; its **current** format version must be identified. Exact ITL format coverage, 40k-track integrity, Unicode, artwork references, ratings, play counts, smart rules, folders, edge cases and fidelity have not been tested here. |
| [libgpod](https://github.com/gtkpod/libgpod) | Read/write files and playlists for upstream-supported classic models using iTunesDB. | Exact classic model, firmware and database checksum variant determine safety. Historically documented support is not proof of current reliability; see upstream [SysInfo](https://github.com/gtkpod/libgpod/blob/main/README.SysInfo). |
| [libimobiledevice](https://github.com/libimobiledevice/libimobiledevice), [ifuse](https://github.com/libimobiledevice/ifuse) | Device discovery/pairing, Lockdown, AFC and filesystem access; iOS backup and restore. | Basic AFC file copying does not register tracks in the native Music app. The media sync service is separate; upstream [issue #735](https://github.com/libimobiledevice/libimobiledevice/issues/735) records that media synchronization is not supported there. |
| [Rustunes](https://github.com/fbiba/rustunes) | Linux Rust implementation of ATC signed sessions and AFC transfers; reads the Music catalog and verifies audio/metadata. The documented tested set is two iPhone 16 Pro Max devices with four specific OS versions; earlier schema versions are explicitly rejected. | Not tested on iPad. Its own limitations say it cannot create or edit playlists, and it does not promise recovery/backup. Its read-only catalog capability is distinct from proven bidirectional playlist import/export. No playlist integration will be advertised until independently verified on actual iPad hardware and firmware. |

**Important:** Rustunes's current minimum database schema corresponds to
iOS 26, so it cannot simply be used for the likely iPod touch iOS 15.x target.
The legacy adapter must be investigated independently for native music
inventory, playlist import/export and sync protocol support on iOS 15.x.
Do not propose upgrading, jailbreaking, wiping or replacing the user's
device merely to make the adapter work.

None of these codebases has been installed or downloaded for this milestone.
The native binary ITL reader is now implemented as an explicitly experimental
read-only adapter. Genuine isolated iTunes 12.10.11.2 populated-library tests
and independently checked Wapititune-generated ITL tests cover selected
metadata, IDs and ordered/repeated playlist members (see README evidence).
A family's long-maintained historical ITL, arbitrary versions and full
metadata fidelity remain unverified. Physical Apple transfer adapters are
not implemented for production.
USB-only discovery was implemented and exercised on Éléonore with service unavailable; no physical device or pairing has been tested.

## Intended user experience

In the familiar native Rust/Qt6 window, the left sidebar lists the library,
playlists and *actual* detected devices. Selecting a connected device opens
a device management dashboard:

- **Résumé**: actual model/OS, capacity and storage categories, last sync,
  pairing/trust state, recognized library, read-only/unsupported status.
- **Musique**: sync all or a user-selected subset of artists/albums/playlists,
  track and file counts, capacity estimate. No automatic replacement.
- **Listes de lecture**: compare local and device playlists, import
  iPad-created lists into the library, export local lists once verified,
  preserve order, duplicate references, device-created names and folders.
- **Synchroniser**: dry-run first, showing additions, updates, space needed,
  items needing a mapping, conflicts, and any proposed removal requiring
  separate explicit approval. Show meaningful progress, cancellation and
  verification. Unplugging the device must not corrupt a catalog.
- **Stockage**: actual values from the adapter only; no fake connected state.
  Unsupported firmware is visible and remains read-only.

## Identity and non-destructive sync contract

A library keeps its source persistent library ID, original track IDs and
persistent track/playlist IDs. Raw IDs from different libraries/devices are
not interchangeable. A canonical local identity maps to each device-specific
identity only after verified matching (persistent relationship, content hash
for ambiguous cases where authorized). A title match alone is insufficient.
Do not modify the original ITL. Store local metadata, source identity and
last confirmed snapshots separately.

Three-way comparison uses host state, device state, and last mutually
confirmed state. New device playlists are proposed for import; one-sided
host edits are proposed for export; independent divergent edits surface
a conflict, keeping both source versions and member ordering. A missing or
deleted list is not an automatic cascade deletion. New-device or unknown-
library state does not authorize changing pairings, initialization,
"Sync and Replace", or erasing a device. The implemented pure-Rust
`plan_playlists` is only a preview of these decisions; it cannot write.
Apply will be a separate capability gated by explicit authorization,
validated device support, backup/recovery plan, stale-plan check and
post-write readback verification.

## Proposed test versions and release gates

| Milestone | Criteria |
|---|---|
| 0.2.x Native catalog | Read-only XML and binary plist; fast indexed 40k browsing; exact metadata/ID/playlist equality on fixtures; no source changes. Qt6 virtual list. |
| 0.3.x ITL migration | Parse a copied actual current ITL from the legacy library after permission. Cross-check source iTunes/XML counts, IDs, playlist order, ratings/play counts and folder hierarchy. Refuse unsupported or malformed variants. Preserve source SHA-256. |
| 0.4.x Device inventory | Read-only supported iPod and iPad model/firmware inventory; observe native Music playlist identities and memberships including a newly created device list. No writes. |
| 0.5.x Device dry-run | Import device-created playlists locally and prepare host-to-device playlist changes against a saved snapshot. Verify conflict and duplicate handling. No device write without approval. |
| 0.6.x Verified two-way native sync | On explicitly authorized test device/media: create/edit playlist natively, pull to desktop, edit on desktop, push back to native app; confirm complete preservation of unrelated tracks, ratings, counts, lists, device/library identity. Verify unplug interruption and recovery. No automatic library replacement. |
| 1.0 workflow | Repeat with target devices and real copied library only after passing migration gates. Users can perform native USB sync with existing apps, without VM. Publish only accurately supported model/OS combinations. |

## 40,000-track responsiveness

Separate the first import (may take time, show progress) from subsequent
opening. The local SQLite catalog stores the source library ID, raw metadata,
persistent IDs, display and normalized sort columns, independently ordered
playlist members with duplicate references, and precomputed track count.
The initial indexed page reads at most 100 rows from an existing database;
the complete library is not loaded into the widget. Query requests bind
values rather than concatenating user input. Catalog build writes a new
atomic local file and refuses an existing destination. The source stays
read-only; no auto-refresh is implemented yet.

Future persistent cache generations must compare source fingerprint (size/
mtime as fast hint, content hash for confirmation), keep the last good
index if refresh fails, and never invalidate an existing visible catalog
during import. The native Qt6 UI must use virtualized lists, asynchronous
cancellable imports, and a worker-backed query model. Unicode normalized
metadata search and guarded multi-rule path association are now implemented
(see current sections below); FTS/keyset paging remain future directions.

Target (not a claim): with 40k synthetic tracks, cold catalog-open plus
first 100 rows P95 < 500 ms, warm P95 < 100 ms, normal search P95 < 150 ms,
no full-table model or media scan on launch. Record real-ITL initial import
time, memory usage, and cold/warm performance on target hardware before
releasing a public claim. Evaluate UTF-8 metadata, duplicate and missing IDs,
broken database recovery, low disk space, disconnect simulation and
uninterrupted UI scrolling.

## First practical workflow: iPad-created playlist → library → iPod touch

This is the first device workflow to ship, ahead of generalized device
management. In the existing native Music app on the iPad, the owner creates
a playlist from the music already there. RockDock must import its ordered
members into the existing local library without duplicating songs, then
prepare that playlist for the iPod touch's native Music app.

The native Rust offline bridge is now functional on **normalized fictional
snapshots**, not yet physical device exports:

```sh
cargo run --offline -- bridge-preview tests/fixtures/bridge.xml tests/fixtures/bridge.json
cargo run --offline -- bridge-import tests/fixtures/bridge.xml tests/fixtures/bridge.json /tmp/rockdock-bridge-new.sqlite
```

The new catalog is separate; the source XML and any existing catalog are
never modified. It contains all prior tracks and playlists plus the imported
playlist (same-name unrelated local lists remain untouched). Device-specific
IDs are independent from host IDs. Require verified mapping to the original
library ID and persistent track ID. An explicitly confirmed numeric fallback
is bound to the exact SHA-256 of the source XML. No title-only matching.
Repeated members and their order survive. If an inbound member is unknown,
the entire local import is blocked rather than silently dropping it. If
the target iPod already contains a mapped track, preview references that
track rather than proposing duplicate media. Any additional media is listed
once per distinct host track, no matter how often it appears in the playlist.
An incomplete target inventory, ambiguous target identity, unverified
mapping or same-name target playlist blocks an automatic proposal. Existing
linked target playlists with differing members need review. No outbound
apply command exists; outbound preview is not actual synchronization.

### What to verify during the first appointment (with owner approval)

- Keep the Windows VM and its original ITL untouched and available as a
  fallback. Identify exact iTunes version, ITL path, source drive inventory,
  model/product type and OS versions for both target devices. Ask the owner
  to approve read-only access before connecting via RustDesk or using USB.
- Export the matching XML in iTunes, close iTunes and shut down the VM
  normally; make an independent stable copy of the ITL folder in a separate
  local workspace and retain a verified backup of referenced media. Never
  mount the same raw disk in two systems. Record original and copy SHA-256;
  never alter the live iTunes database. The first session is consultation
  only, with all Apple devices unplugged; no new media folder scan is needed.
- Confirm native Music app currently works on both devices and create a small
  clearly designated playlist manually on the iPad (the owner can do so).
- With explicit separate trust/pairing permission, only ordinary supported
  device discovery (usbmuxd, Lockdown). Do not issue sync, init, erase,
  jailbreak, reset pairing, change sync owner, or enable automatic iTunes sync.
  If access is denied, stop. No app replacement or cloud migration.
- Investigate read-only AFC access to the native catalog, **only after a
  device is identified**. [Rustunes upstream method](https://github.com/fbiba/rustunes/blob/master/docs/01-overview-and-methodology.md)
  documents read-only capture of the Music database and its WAL via AFC
  with consistency checks on a tested iPhone; this is evidence for an
  approach, not proof of access on these models/OS. Use only authorized
  media partition paths; do not scan personal application data. Confirm
  consistent database/WAL snapshot or stop.
- Verify schema/version and exact native Music playlist order against
  the owner's small test list including repeated members (if device UI
  supports them). Verify identities versus a copied ITL/XML from the
  VM. Only then build an actual normalized adapter for that version.
- Write capability is a later, separately authorized stage; prefer an
  isolated test device, create an ordinary test playlist, verify no unrelated
  change, read back and recover on interruption. Use ATC-compatible signed
  media operations rather than hand-editing a live device database.
  Verify direct native Music playback and playlist membership on the iPod.
  Until this passes on the target iOS version, the production UI remains
  read-only with sync disabled.

Upstream's experimental [receiver operations notes](https://github.com/fbiba/rustunes/blob/master/docs/05-receiver-operations.md)
document playlist experiments on a recent iPhone, but the current released
Rustunes app still lists no playlist creation/editing support and rejects
older schema versions. No tested native iPad → iPod bridge has been found
that can be assumed to work on the actual target hardware. Classic libgpod
is not a substitute for iPod touch iOS support.

## ITL safety and current evidence

A real empty iTunes 12.10.11.2 library generated solely for this project
was parsed intact (0 tracks, 14 system lists). A populated synthetic binary
fixture tests the projection but is not real Apple-generated metadata.
The bounded parser refuses malformed envelope/count/metadata/member lengths,
128 MiB compressed and 512 MiB expanded-data limits, and changing or
nonregular source files. Unknown binary fields are preserved as bounded
opaque parser data; known smart criteria/info are binary. Source ITL is
never written. No binary ITL writer exposed. The explicit experimental
metadata flag prevents device bridge planning even when a mapping is
supplied until real cross-checks verify persistent IDs. Qt now offers a
separate multi-prefix path review/association stage without reading audio,
including missing and ambiguous targets.

### Offline transaction laboratory (not an Apple protocol)

`rockdock lab-simulate NEW_DIRECTORY` creates a new marked private fictional
device directory, stages only generated byte payloads (no music), verifies
SHA-256, capacity and persistent identity, keeps duplicates and their order,
and simulates an interruption/resume. No USB or existing directory is written.
The tests model journal recovery before and after state commit, collision and
space failures. This cannot establish iPad/iPod compatibility; the real protocol
adapter remains gated by consent, verified read-only inspection and hardware
tests. Corrupt staging fails closed; no speculative repair.

### Actual read-only discovery interface

The native Rust controller invokes the distro's libimobiledevice tools
at /usr/bin (no package installation). Explicit detection runs
`idevice_id --list` (USB only); it exposes no raw UDID in reports,
does not persist identity and distinguishes unavailable service from
successful empty lists. Explicit selected-device inspection revalidates
the identity in the refreshed list and asks only ProductType and
ProductVersion with `ideviceinfo --simple --udid ... --key ...`.
Local headers document that the simple Lockdown client avoids automatic
pairing/session handshake. No default ideviceinfo handshake, pair,
AFC/ATC, Wi-Fi discovery, sync, erase or device writes are invoked.
Commands timeout, and denied reads fail closed. On Éléonore the actual
libimobiledevice 1.4.0 tooling exists, but usbmuxd was unavailable
(idevice_id exit 255); we do not start it. Real connected iPad/iPod
detection/model/OS results have not been tested yet.

### Native Music SQLite copy inspection

Upstream public [Music database notes](https://github.com/fbiba/rustunes/blob/master/docs/04-media-library-database.md)
and [database version observations](https://github.com/fbiba/rustunes/blob/master/docs/09-ios-updates-and-database-versions.md)
identify distinct internal item/container IDs and host sync PIDs, membership
positions and database versions 2350000, 2400060, 2410000. These observations
are from newer iPhones, **not a proven iOS 15 iPod touch schema**. RockDock
recognizes only these version values with strict required table/column/type
checks; every extraction is explicitly experimental, even recognized versions.
Unknown versions report schema evidence only, without executing track joins.

```sh
rockdock inspect-ios-snapshot /path/to/COPY.sqlitedb --wal /path/to/COPY.sqlitedb-wal
rockdock inspect-ios-snapshot /path/to/COPY.sqlitedb --wal /path/to/COPY.sqlitedb-wal --playlist 200
# Only if source owner knows the copy was fully checkpointed:
rockdock inspect-ios-snapshot /path/to/COPY.sqlitedb --checkpointed
```

Copies explicitly supplied by the user are read with nofollow and size limits;
a private temporary directory receives a bounded rehashed DB/WAL pair. Source
hashes and file identity are checked twice; no SHM is copied or created in
the user's source directory. SQLite integrity check and query-only/read-only
mode apply to the staged database, with a 15-second query budget. WAL header,
page sizes, salts, chained checksums and complete commit boundaries follow
[SQLite's file-format specification](https://sqlite.org/fileformat2.html#walformat).
Stale trailing WAL frames, uncommitted tail or corruption fail closed;
matching hashes do not prove the original remote acquisition was atomic.
A real upstream database may require collations unavailable locally; that
case remains blocked until independently understood.

Visible ordinary playlist candidates are listed apart from hidden, primary,
special, folder and smart lists. Membership rows retain actual order,
duplicates, native item/occurrence IDs and candidate host sync ID (signed
64-bit converted to 16-digit hexadecimal). Native ID and host ID never
interchange. Zero sync ID, cloud/nonlibrary/unresolved identity remain
unverified; no automatic import or physical sync. Synthetic real-SQLite
DB and WAL tests verify newest committed member, corruption rejection and
byte-identical original copies. Qt inspection and CLI are usable on copied
files; no user's source library or actual device was read.

### First supervised session (consent, no device changes)

1. Keep the existing VM operational; with the owner's consent export a
   fresh iTunes XML alongside a **copy** of the ITL and any relevant
   library-sidecar files. Compare counts/IDs, sampled real playlists,
   ordering, ratings/play counts with iTunes; never modify originals.
2. With the owner, read device model and iOS/iPadOS version, disable
   automatic syncing if needed in the existing known-safe iTunes setup
   under the owner's control, and retain a tested backup.
3. Only after explicit separate trust/pairing approval from the owner,
   investigate read-only acquisition of exact MediaLibrary.sqlitedb and
   its WAL using AFC read-only handles; do not mount RW, use default
   auto-pair handshake, scan unrelated files or issue ATC commands.
4. Independently compare a small playlist created in the native iPad
   Music app with copied DB membership and desktop XML persistent IDs.
   If schema, ownership or identities are uncertain, stop and document.
5. No target writes before real native iPod read-only verification, confirmed
   mappings, readback/recovery design and separate explicit approval.

### Candidate match to the local library (implemented; copied DB only)

After inspecting a copied native playlist, Qt can compare its candidate host
sync PIDs against the opened catalog. A unique *exact* hexadecimal PID must
also agree on title, artist, album and duration (within 2 ms); same title
alone, duplicate IDs, cloud-only rows and missing/contradictory data never
resolve. Candidate provenance is not certified by this comparison. The
experimental ITL metadata path is not eligible for this import.

An eligible result requires independent confirmation against the native
Music playlist and the known host library. A second explicit confirmation
creates a new editable **local** playlist, preserving exact order and
repeated members; neither the copied DB/WAL nor media files are written.
A reinspection token binds the observed snapshot and host raw metadata.
The local transaction rechecks host metadata, validates host library
identity, and deduplicates repeated import attempts; stale review or
unresolved rows fail closed. Device writes remain blocked.

The read-only first session must use a copy of the user's actual ITL
and an iTunes-exported XML, plus known native Music test playlists on
both iPad and iPod touch. Test two same-title tracks, repeated track
occurrence, exact ordering, and one playlist edited on iPad. Compare the
native DB and WAL only if an authorized safe acquisition is possible,
then review candidates in the local RockDock copy. No iPod write until
both real acquisition and independently verified mapping pass. Do not
use third-party companion apps, default auto-pair, filesystem RW mount,
or reset/erase/replace the media library. Keep VM and backup intact.

### Read-only transport gate for the first *real* device session

The actual target iPod touch generation/OS is to be read from its Settings
and verified by the existing USB-only, simple Lockdown discovery. An iOS
15.x Music schema is still explicitly unsupported until independently
observed. The public [Rustunes methodology](https://github.com/fbiba/rustunes/blob/master/docs/01-overview-and-methodology.md)
currently documents actual tests of one recent iPhone on iOS 27.0.1/27.2,
not physical iPod touch or iPad tests. Older 26.x database version evidence
and static analysis are not equivalent to those target-device tests.

Before connecting, owner approval and verified backup are prerequisites.
Do not call `idevicepair validate`: upstream
[idevicepair](https://github.com/libimobiledevice/libimobiledevice/blob/master/tools/idevicepair.c)
uses the auto-pair-capable handshake for that command.
A future acquisition adapter must use an existing separately owner-approved
USB trust record, `lockdownd_client_new` (not `_with_handshake`),
a strictly existing authenticated session and `com.apple.afc`. On refusal,
expired trust or unknown model/version, stop with no retry that pairs, resets,
or modifies the device. No credential or raw UDID in logs.

Limit the transport to the two candidate paths; the implementation must
first verify this exact location on the approved device:
`/iTunes_Control/iTunes/MediaLibrary.sqlitedb` and matching `-wal`.
That location is documented by [recover_itunes](https://github.com/kluete/recover_itunes)
and [pymobiledevice3 discussion](https://github.com/doronz88/pymobiledevice3/issues/297);
availability on target iOS 15 isn't established. Use `AFC_FOPEN_RDONLY`
only, bounded local destination, regular files, two consecutive coherent
copies of DB/WAL with local hashes and identical lengths before accepting.
Do not use remote `GetFileHash`; Rustunes reports a resource leak during
repeated calls. No recursive scan, file service write, remote lock, ATC,
live SQLite edit, Wi-Fi pairing, or music copying during the first session.
If WAL absence or consistency cannot be independently confirmed, do not
pretend the snapshot is checkpointed. Stop safely and keep VM untouched.

### Configurable fictional target profiles (LAB only)

The Qt LAB panel may choose fictional iPod touch, iPad or iPhone target names,
with scaled fixture capacities 4096, 768 (exact fit) or 512 bytes (insufficient).
These are **not** physical device specs or OS compatibility claims. The same
synthetic playlist, repeated membership and pre-existing independent playlist
exercise each profile. Choose no interruption, staging interruption, publication
interruption, or interruption after commit. Insufficient space refuses before
any new media publication or revision and retains the independent list.
All 12 successful target/fault combinations at exact-fit capacity and explicit
capacity refusal tested. Native Qt rendered exact-fit after-commit resume and
insufficient-capacity refusal; physical synchronization remains disabled.

### Copy-only ITL/XML consistency comparison before supervised testing

`rockdock compare-itl-xml COPY.itl COPY.xml` compares the original copied
libraries directly, not media files or a modified catalog. It emits aggregate
track-ID/PID uniqueness and matching counts, listed-field mismatch counts,
playlist PID/name/folder/parent/order and unresolved membership summaries,
unassessed XML field names, diagnostic date-offset histogram and both copy
SHA-256 values. Legacy file URIs are compared logically without opening media.
Identity candidates are evidence to review, **never physical compatibility or
sync authorization**; output explicitly sets both false.

Genuine iTunes 12.10.11.2 local sample: library PID concordant, 19/19 track IDs
and PIDs matching, 9/9 XML playlist PIDs/order/parent relations matching,
5 extra identified ITL internal system lists. The listed metadata comparison
found 19/19 Date Added values differed by -18,000 seconds (ITL minus XML);
other listed compared fields had no mismatch. The consistent offset is a
diagnosis from this winter Montréal Wine sample, not a verified historical
timezone conversion; DST and different systems require explicit analysis.
Use the original paired XML as authoritative for dates until this is resolved.
Unassessed/absent fields are not considered proven fidelity. Keep physical
synchronization disabled and the existing iTunes VM intact.

If the paired XML is authoritative, import it into the new copied local
catalog without changing references. Then **Fichier → Bibliothèque →
Associer les emplacements des morceaux…** supports multiple explicit
Windows/UNC source prefixes and local roots. The review checks path presence
and size only, not audio content, and highlights missing, ambiguous,
non-regular and conflicting paths. Only existing eligible references are
updated after fresh confirmation; already-accessible references need
additional confirmation. Original URI, track identities, playlists and
metadata are preserved. The last explicitly applied path-only batch can be
undone, including after ordinary metadata edits, unless its current location
fields have changed. A complete private report can be exported to a new
file. No media data read, copied, moved or rewritten.

Older CLI compatibility import `cache-build COPY.xml NEW.sqlite --map
'OLD_PREFIX=/chosen/root'` and experimental ITL import `--map` only transform
reference metadata without checking existence. Prefer the interactive
review or `preview-locations` / `apply-locations` for migration. An actual
19-track copied ITL with Z:/ paths was tested in an isolated no-home,
no-USB/no-network namespace: mapping to deliberately absent Linux roots
correctly reported 19 missing and refused all application. This is not
device synchronization or proof of a correct historical audio file.


## First supervised device session: additional safety gate

Keep the existing VM untouched and preserve the original ITL and all linked
media. Apple states computer-synced content such as imported CDs/MP3s is not
included in a standard device backup (https://support.apple.com/en-gb/108771);
a generic device backup alone is not sufficient. On the existing working
iTunes VM, first export iPad-created playlists in XML via File > Library >
Export Playlist (https://support.apple.com/en-euro/guide/itunes/itns2998/windows)
where available, preserve the paired ITL and XML and use copies for inspection.
Never choose Remove and Sync on any physical target
(https://support.apple.com/en-gb/108347). Genuine iTunes XML file exchange
preserves exact track identity/order/duplicates when tracks are already
present, but importing the same playlist XML creates a separate playlist
with the same name and a new playlist ID/PID (observed on 12.10.11.2).
This is not a proof of iPad/iPod media database write capability.

### Two-copy iPad → computer → iPod preview (no writes)

The local copied-database review now extends to a second, separately supplied
Music SQLite/WAL snapshot. This is useful for the first family appointment
after read-only media capture has been authorized and the two devices' native
playlists checked manually. The expected schema versions are still from recent
iPhones; **iOS 15.x remains unverified** and unknown schemas fail closed.

```sh
rockdock preview-ios-route HOST_CACHE.sqlite SOURCE_PLAYLIST_PID \
  IPAD_COPY.sqlitedb --wal IPAD_COPY.sqlitedb-wal \
  IPOD_COPY.sqlitedb --wal IPOD_COPY.sqlitedb-wal
# Use --checkpointed only for a knowingly checkpointed copy.
```

The source playlist's occurrence ordering is preserved. The preview compares each
source member with the selected host library's persistent ID and metadata, then
looks for an unambiguous candidate in the target's copied inventory. Duplicate
target IDs, missing mappings, differing title/artist/album/duration, same-name
or linked target playlist conflicts and identical source/target snapshots are
not silently overwritten. Distinct native database PID candidates are required
before labelling the comparison complete. A missing candidate on the target
does not authorize copying and does not establish absence of media on disk.
Potential bytes count distinct missing candidates once from source metadata;
unknown sizes are shown separately and target capacity is not verified.

The report includes a deterministic preview token binding the source review
and target database/WAL hashes. It is not an apply token: there is **no** write
path, no automatic USB acquisition, no pairing/trust changes and no USB/AFC/ATC
calls. All three inputs remain unchanged. The separate explicit host-only
playlist import reviewed above remains available; real iPod export awaits
physical native-Music confirmation using the exact model/OS. A synthetic test
exercises an A–B–A route, a duplicate target PID, a target unmapped track,
existing playlist conflict, stable preview token and unchanged hashes.

### Verified synthetic backup (not a physical-device backup)

The laboratory can make a separate new private backup of its own marked
fixture only. It refuses a pending journal, an unexpected media filename,
changed source state, nested destination or existing destination. Every
payload is checked against the original simulated track SHA-256; every
playlist and ordered member reference is preserved. Independently reopening
the backup after later edits to the fictional source reproduces the original
state. Testing uses a fictional 32 GiB capacity with 384 generated bytes, not a
claim about measured device capacity. This is not Apple backup/restore and
does not establish recovery of an iPod or iPad. Preserve the existing iTunes VM
and backups; no physical erase, replacement or sync is offered.

### Optional existing-trust AFC capture laboratory (not enabled in the app)

Upstream [Rustunes Music database observations](https://github.com/fbiba/rustunes/blob/master/docs/04-media-library-database.md)
establish the relative AFC path `iTunes_Control/iTunes/MediaLibrary.sqlitedb`
and WAL companion on a recent iPhone, not on the target iPod touch iOS 15.
The documentation also describes reading local copies, never opening SQLite
against a device. No iOS 15 schema or AFC-access result has been established
here. In particular, AFC access is **separate from native Music sync**, and
[libimobiledevice #735](https://github.com/libimobiledevice/libimobiledevice/issues/735)
does not establish ATC synchronization support.

A separate optional example compiles against Éléonore's installed public
libimobiledevice 1.4.0, libusbmuxd 2.1.1 and libplist 2.7.0 headers/ABI:

```sh
cargo build --offline --example trusted_afc_capture --features trusted-afc-lab
# Non-device smoke:
target/debug/examples/trusted_afc_capture --help
```

This helper is not shipped or enabled by the default app. Its only possible
physical experiment is after a separate explicit owner authorization,
selecting a USB fingerprint already returned by the normal read-only device
discovery, and **only when the owner has already established trust using a
known legitimate process**. No trust prompts are accepted on the owner's
behalf. The optional helper requires an explicit existing-trust read-only
confirmation flag; no auto-start on launch. If the host has no existing valid
trust record, it stops. It never attempts to pair, validate pair, unpair, or
generate a new record. The public
[Lockdown API](https://github.com/libimobiledevice/libimobiledevice/blob/master/include/libimobiledevice/lockdown.h)
distinguishes `lockdownd_client_new` (no pairing/session) from automatic
handshake; this helper uses the former then requests a session using the
existing host identity read from local usbmuxd. The upstream
[`idevicepair validate` implementation](https://github.com/libimobiledevice/libimobiledevice/blob/master/tools/idevicepair.c)
currently invokes automatic handshake, so we do not use it. No arbitrary
remote path, debug logging, core dump, alternate usbmuxd socket, escrow-bag,
HouseArrest/AFC2, root filesystem, mounting, Wi-Fi or ATC. Only
[`AFC_FOPEN_RDONLY`](https://github.com/libimobiledevice/libimobiledevice/blob/master/include/libimobiledevice/afc.h)
is used as the file-access mode, and no file-write/delete/rename API is
declared. Pair records are not printed or persisted. The process has a
180-second deadline; if interrupted a private partial local directory may
remain, but it lacks the successful manifest and must not be used.

The transport-independent copy engine (tested with synthetic SQLite/WAL):
- checks explicit selected identity before, between and after reads;
- stats only DB, WAL and SHM, refusing missing DB/WAL or ambiguous checkpoint
  assumptions; no SHM bytes or unrelated files read;
- copies DB and WAL once into a new 0700 local temporary directory (files
  0600, combined cap 512 MiB); a second independent read feeds only SHA-256;
- accepts only matching hashes, byte counts, stable stats and the existing
  local header/WAL checksum/SQLite integrity validation;
- emits `VERIFIED_COPY.json` only after success; an unknown schema yields
  `unsupported_schema` and no native playlist import authorization.

The optional C-library transport itself has **not** been executed on a device.
Its first test must be an owner-approved read-only inspection of the exact
model/OS, not an automatic trust setup or sync. Failure, lock screen or
unknown schema means stop/inspect only. No physical backup/restore, firmware
operation, or native playlist write is implemented. Keep the original VM,
iTunes library, all referenced music and settings intact.


### Reviewed copied playlist → owned editable native ITL

The copied Music review can now target the actual explicitly owned editable
native ITL, rather than storing the new playlist only in a SQLite overlay.
This is an independent local-only action; the native Music device itself
is still never changed. The existing generic SQLite review stays separate.
Select the copied source playlist and an owned ITL, enter the desired new
name, compare and independently verify all ordered persistent-ID/title/
artist/album/duration candidates, then confirm creation. Review requires
exact current derived-index revision and ownership marker; the token binds
the source DB/WAL hashes, selected list, destination ITL canonical path,
destination revision/owner marker/library PID, requested name and every
mapped host numeric ID and persistent ID. Changing either input or the name
requires a fresh review. Unknown schema, missing/ambiguous identity,
metadata disagreement, same-name or linked host-list identity, stale input
and cancellation before commit are refused.

Only the existing native `CreatePlaylist` transaction can publish the
ordered members; it preserves unrelated tracks and lists, creates a unique
backup of the original revision and refreshes the disposable read-only
index. Repeated occurrences A–B–A remain in the exact order. No device or
media write occurs. Historical Apple-authored originals are **not** made
editable by this feature. The generated/adopted owned ITL graph is still
experimental; source and device namespaces are not certified merely by
matching PIDs. The owner must use an independently verified library copy
and inventory. The synthetic unit test exercises original ITL/source DB
hash preservation, exact backup, ordered duplicates, stale source and
destination, requested-name changes, cancellation, linked PID/name
conflicts and unowned original rejection; the separate Qt smoke
`qt-desktop/tests/ios_native_import.py` uses only fabricated metadata and
copied SQLite/WAL. Physical iPad/iPod transfer remains unavailable.

The first family appointment can exercise the local import if their copied
schema and editable ITL qualify, but cannot establish a native iPod write
or full migration of the long-maintained historical ITL. Keep the VM.

### Optional classic iPod copied binary inventory (experimental)

See [CLASSIC_IPOD_COPY_INVENTORY_FR.md](ROADMAP/CLASSIC_IPOD_COPY_INVENTORY_FR.md) for the separately invoked, pinned pygpod 0.2.3 local-copy inspector. Generated fixtures for uncompressed iTunesDB versions 25/48 pass read-only inventory and repeated ordered membership checks. This is not physical iPod testing, not an iPod touch/iOS adapter, not a device writer, and not a normal runtime dependency.
