# Wapititune

A Linux-native music library and device-management project. The long-term
goal is a simple, offline-capable replacement for legacy iTunes workflows,
including library migration and future Apple-device synchronization.
Apple-device synchronization is not available in the current version.

**Pre-alpha source in active development. Apple-device synchronization
is planned, not available in this version.** Wapititune uses an optimized native Rust engine and Qt6
desktop. The binary ITL is the authoritative library for newly generated,
version-gated Wapititune-owned libraries. Existing iTunes ITLs open read-only;
unsupported historical versions and arbitrary native writes remain blocked.
SQLite is a disposable derived search index for direct ITL mode; earlier local
SQLite catalog workflows remain available for migration and testing. The
Python reference is not the production application.

## Implemented vs tested / Implémenté et testé

Implementation is not equivalent to acceptance testing. Every feature below
lists the working scope and the evidence/remaining gate.

| Feature | Implemented | Tested |
|---|---|---|
| Native Linux Qt6 desktop | Yes: catalog, filters, artwork, menus, playlists | Real Qt tests on isolated desktop, 19-track iTunes export and 40,000 synthetic tracks; physical desktop acceptance ongoing |
| Folder import and incremental additions | Yes in local legacy catalogs: references or explicitly chosen staged copies. New owned ITLs: explicit reference or confirmed organized-copy first fill, and later transactional file/folder/drop append with separate media root | Native Qt folder/drop/reference and confirmed organized copy, cancellation, duplicate no-op, prior ITL backup, source/copy SHA and immutable provenance tests. Genuine isolated iTunes confirmed four PIDs, twenty fields, two original plus two copied absolute paths and repeated playlist order; first managed fill independently retained the empty library PID, all three track PIDs and exact paths. Actual Qt 12 first-fill sessions validated invalid root, cancellation and commit-gated Remember. An earlier large local scan identified recoverable parsing failures; fallback-heavy 600 synthetic warm benchmark 3.968→2.266s, not a cold-library speed claim. |
| Native mixed-source compatibility review | Explicit read-only CLI/Qt preview groups eligible audio profiles, recognized potential media suffixes not examined, unverified native profiles, recoverable scanner warnings and sidecars; up to 100 exact paths per group. Whole native recognized-unsupported selection refused before any ITL/copy; user must manually choose a compatible selection, no automatic subset. | Actual synthetic Qt mixed WAV/M4V/PDF/sidecar report and refusal, source ITL/owner/media bytes exact. Core initial/reference/managed/drop/legacy, unsupported M4B, no-copy/cancel and bounded example/count tests; recoverable malformed audio retains prior warning/skip behavior, warnings surfaced. Not a generalized video/book writer. |
| Progressive import preview | Yes: temporary bounded track/artist/album view, lazy local artwork, explicit playback, cancellation before atomic final ITL/ownership publish; not the master | Actual offscreen isolated Qt synthetic: first row ~112 ms; album/art and explicit muted playback ~192 ms; cancel leaves target empty, successful owner marker mode 0600 and SHA exact. No cold real-library speed claim; preview play stops when closed. |
| XML library and playlist exchange | Yes: order, repeated occurrences, persistent ID matching and safe local revision | Genuine iTunes 12.10.11.2 roundtrip preserved A–B–A order, new iTunes playlist ID assigned; broad version compatibility not proven |
| Binary ITL read / direct opening | Experimental version-gated direct Qt file/folder open, private read-only hash index and explicit Windows path mapping; no media scan | Genuine empty, 19-track and observed 12.10.11.2 playlist-folder ITLs; native 40k fabricated data first populated frame 2.841s cold / 1.003s cached end-to-end, repeated order and mapped UI/readonly guards verified. Date Added discrepancy remains; owned 40k warm marker A/B 4.411→1.127s median (variable samples, same source/index, no media scan); arbitrary historical libraries are not certified |
| Historical ITL path review | Direct read-only file/folder opening plus explicit multi-prefix Windows drive/UNC mapping; stat-only review, all matching destinations must pass, unmatched paths stay unchanged, private disposable index | Actual isolated Qt five cases: missing/colliding/ambiguous rules blocked, a target changed after review refused, explicit C/D approval opens cache mode 0400 while unresolved UNC, PIDs and A–B–A remain; original bytes unchanged. Arbitrary historical versions remain unverified. The supported version now rejects missing mandatory track/playlist sections, mismatched MSDH section counts and demonstrable known-record undercounts; older derived indexes are not reused (cache format v5). Ten new malformed-structure cases and valid empty/padding controls pass; residual/trailing-data tolerance is unchanged. This is not arbitrary ITL integrity certification: compare the same-time independent XML and counts. |
| Native binary ITL editing | Experimental: owned new independent 12.10.11.2 ITLs only; ordinary playlist create/rename/delete/order/duplicates, native folder create/nest/move/rename, frozen smart playlist creation for verified simple genre/year rules, selected batch metadata fields, transactional backup; local recommendation playlist | Genuine iTunes 12.10.11.2 accepted five successive edits on 24 synthetic tracks; 24/24 persistent IDs, 20/20 checked field categories, exact six repeated playlist occurrences and all 12 common lists. Original preserved; stale hash/external edit protected. Actual Qt native editing, repeated occurrence move/remove, metadata/recommendation, source hashes, and fresh localized OOBE with matching ownership marker passed. Genuine iTunes nested and moved folder hierarchy, persistent IDs and repeated order verified separately; actual Qt native folder dialogs/cycle refusal and historical unmarked gate pass. Actual Qt frozen smart preview/confirmation/stale/historical gate and immutable membership after metadata change, and native batch two unique tracks in A–B–A preserves selected playlist context, exact fields and media/ledger; explicit mixed-field clear removes a nullable value only from selected unique tracks, with cancellation and historical refusal. Other ITLs, unsupported metadata, arbitrary/live smart rules and folder deletion, arbitrary concurrent writers and native hardware sync remain blocked. |
| Native one-step library undo | Reviewed exact previous ITL/owner revision from an eligible new ordinary playlist or metadata edit; explicit confirmation and receipt bound to current local marker inode, same media identities and ledger. No media undo, arbitrary recovery, automatic undo chain or redo action. | Actual isolated Qt schema1 and schema2 restore with cancellation/stale/historical/tampered backup/unsupported action refusal, repeated order, exact recovery backups and unchanged original/managed files; restored revision has no implicit undo grant. Requires a local filesystem supporting user xattrs; otherwise edit is saved with undo unavailable. |
| Create playlist from selection | Native owned or local editable catalog, explicit name and ordered selection preview (Ctrl+Shift+N), preserves duplicate occurrences in one transaction; unsupported historical/remove actions unavailable. | Actual isolated Qt A–B–A ordered list on both native and local catalogs, two cancelled previews, stale selection/revision refusal, hidden menu shortcut, exact native backup/ledger/media unchanged. |
| Binary ITL write / new ITL master | Experimental independent 12.10.11.2 constructor, new-file scan and new-copy repair of its earlier shared-string-table bug; no general in-place writer | Genuine iTunes accepted empty and mixed-format synthetic candidates, then 24 shuffled multi-artist/album tracks with exact metadata, PIDs and repeated playlist items after correction. A large controlled corrected-copy re-export matched track persistent IDs, locations, core metadata and exposed playlist memberships; native XML normalized some comments and Wine Date Added showed a timezone discrepancy. Rust synthetic 40k build/read-back 6.614s debug. Full historical version coverage, general in-place edits, recovery and Apple device sync not certified. |
| Local playlists, folders, smart rules, metadata edits | Yes: local overlays and constrained smart rules; source untouched by default | Rust and native Qt regressions; native Apple smart rule editing not implemented. Actual historical smart/Genius notice and XML opaque rule/membership export warning verified; no live rule re-evaluation claim. |
| Local playback, artwork, recommendations | Yes: local playback and artwork; native owned ITLs can create ordinary playlists from local recommendations. Legacy and owned native ITL catalogs support explicit recording-ID association and optional selected-track ListenBrainz lookup; native identity lives in a private registry, not a fabricated ITL field. Native recommendation-specific refresh pending | Actual native Qt transport from synthetic FLAC, Ogg Vorbis, ALAC/M4A and PCM WAV scans, with play/pause/seek/volume/resume and source/ITL hashes unchanged (some channel/bit depth metadata is omitted by constructor); missing-file dialog/preserved queue and scope, keyboard/shuffle/repeat/explicit resume, native local-recommendation playlist test and public-seed ListenBrainz test; owned native registry/core mocked ranking and stale-revision refusal, actual isolated Qt association/consent and native A–C–B playlist with old A–B–A unchanged; exact recording identity coverage varies, online matching is opt-in, current native live provider not tested |
| Mini-player and local multimedia controls | Reversible artwork-only compact player with three transport controls and a return arrow, sharing the existing player and queue; local session-bus MPRIS exposes current loaded track metadata and standard controls without a file path, startup autoplay or URI opening | Actual isolated Qt square artwork mini-player playing/paused, previous/next, queue/state restoration, modal guard, hidden-menu shortcut and maximized restore; actual private D-Bus smoke play/pause/seek/navigation/volume/shuffle/repeat, stale seek ignored and remote URI refusal, unchanged sources. Physical Plasma widget/key acceptance not yet tested, disable with `WAPITITUNE_MPRIS=0`. |
| Other local media | Read-only category views for video, podcasts, audiobooks and books; local playback where supported; guarded PDF/EPUB references; version-gated observed ITL fields | Genuine synthetic iTunes export/category oracle and actual isolated virtual Wayland video frame, audiobook playback and guarded PDF. Native ITL creation/append is experimental for a narrowly verified unprotected AAC-LC M4B audiobook profile only (see [constraints](ROADMAP/NATIVE_AAC_AUDIOBOOK_PROFILE.md)); other native non-music writes and actual device playback are not verified. Distinct Musique/Morceaux, music facets, scoped column browser and Tous les médias (combined), dedicated Audiobooks and other categories. Actual isolated Qt mixed-category and menu/hidden Ctrl+M tests keep music scoped and explicit mixed A–book–A playlists intact, including navigation; unknown historical category evidence may default to music. Independent native reimport confirms Master both, Music/Downloaded only music and Audiobooks only the book, exact source/backup SHA. No general UI category parity claim. |
| Explicit local audio file details | Get Info File tab separately inspects one selected local audio file on demand, bounded read-only; detected properties never overwrite library fields. | Actual isolated Qt pointer click PCM 22.05kHz stereo 16-bit, duration; native stored Channels absent and unchanged; protected/remote refused, original media and ITL hashes exact. Core WAV/FLAC/Ogg/ALAC observations, cancellation, links and unsafe paths refused. |
| Explicit FLAC text file tags (GUI and CLI) | Separate explicit GUI action and CLI review + token/confirmation, ordinary legacy-catalogue local FLAC only, supported text/track/year fields are set, no auto catalogue update; direct/imported-historical ITL, managed paths, MP3, clearing and unsupported fields blocked. | Actual synthetic CLI and 13 focused core tests: exact backup, vendor/unrelated comments/other metadata blocks and audio tail preserved; invalid token/type/unconfirmed/managed/historical/MP3 refused, no-op no backup, catalogue SHA intact. Actual Qt selected fields, cancel/stale/confirmation and disabled restricted sources, exact backup and catalogue unchanged. No general tag editor; see [scope](ROADMAP/FLAC_FILE_TEXT_TAGS.md). |
| Strict MP3 scalar text file tags (GUI and CLI) | Explicit preview and confirmation on ordinary local legacy catalogue only, strictly accepted original ID3v2.3/v2.4 and seven fields; no automatic library update; same separate physically-edit-file dialog as FLAC, not ordinary Get Info save | Actual synthetic CLI and Qt both strict v2.3/v2.4 profiles, explicit field selection, stale/cancel/unconfirmed refusal, and four additional guarded Rust tests passed; exact untouched frames/padding/tail and decoded PCM, verified original backup, refusals for malformed/ambiguous/secondary/managed/ITL/unsupported AAC inputs. No broad MP3 compatibility claim. See [scope](ROADMAP/MP3_FILE_TEXT_TAGS.md). |
| Native edit performance | Reuse the exact already verified before/after projections under the same transaction; independent graph/readback, backup, marker and ledger checks retained | Same-flags release 40k synthetic create median 3.054→2.266 s (25.8% less); rename/reorder/rating/artist-album similarly ~2.21–2.25 s versus ~3.03–3.07 s. Derived index ~1.015 s unchanged; not a cold HDD scan claim. |
| Album browsing performance | Index album and effective album artist in newly built disposable/optimizable catalogs | 40k synthetic warm Rust facet median 107.503→11.617 ms, exact group/page/search/Unicode results; existing readonly cache never modified on read. |
| Continuous library browsing | Tracks and category views, playlists, albums, artists, genres, composers, column browser, progressive import preview, diagnostic and device selectors use bounded virtual views without manual page buttons. Artwork is lazy; internal window queries remain. | Actual isolated Qt 40k synthetic catalog including 6k albums, grouped and large artist views, first/last rows, search, repeated B-A-B and selection. Final first window 16.63 ms, end 31.64 ms, search 154.35 ms incl. debounce; no cold disk or frame pacing claim. Diagnostic and Android selectors retain identities across windows; synthetic progressive import remains cancellable with unchanged prior catalog. See [continuous browsing](ROADMAP/CONTINUOUS_TRACK_BROWSE_FR.md). |
| Historical relative-path mapping | Explicit original iTunes folder `.` rule for relative paths, not inferred from new directory; canonical local target and known size checks; readonly derived index version v6. | Rust 13/13 ITL checks including relative paths, literal percent, Unicode, traversal and symlink refusal; independent editable copy keeps absolute externally referenced media unchanged. General historical conversion/writing is not supported. |
| Aide IA / local assistant | Disabled by default; persistent opt-in in Preferences does not open an authorization. Natural-language request stays in a same-user Unix socket session for up to five minutes, with explicit selection or whole-catalogue metadata scope; bounded prompt/search/JSON and capability. Selection exposes title, artist, album, genre, duration and temporary IDs; catalogue results also include persistent ID, year, rating and play count when present. No automatic internet transmission or account connection. The assistant proposes a new playlist, always reviewed and confirmed in Qt; no direct audio, paths, tagging, deletion, device or existing-playlist changes. | Actual isolated Qt and independent CLI: default denied, preference click and persistence across restart without authorization, prompt retrieval in both scopes, session permission, refusal, replay, revoke, changing catalogue, pending proposal only and confirmed C-A-C native ITL with exact original/backup. Core local bridge 4/4 and settings 7/7; synthetic 40k search and native recommendation/continuous browse/Flow/Visual regressions passed. See [local assistant](ROADMAP/LOCAL_ASSISTANT_FR.md). |
| Remote local assistant / phone consent | Separate, explicitly activated in-session lease for owned editable ITLs only (2 h, 20 prompts, 5 min per prompt, 128 search calls). Same Linux UID/capability; bounded music metadata, one reviewed new playlist per request, one-time nonce and hash confirmation via the already connected local assistant; no media/device/existing-playlist write, no network listener or persistent authorization. Trusts the same OS account, not cryptographic proof of Dot/phone identity. | Actual synthetic Qt/CLI proof of two sequential native playlists with independent remote confirmations, cancelled proposal, wrong nonce/hash/replay/refusal on stale source, historical denial, restart disabled, switch/close/revoke, exact original media/owner/backup verification. Core peer/token/expiry/one-shot handoff and 40k search regression. See [local remote consent](ROADMAP/REMOTE_ASSISTANT_FR.md). |
| Sign in with ChatGPT | Experimental native browser sign-in: dynamic OpenAI registration, exact loopback callback, PKCE, state/nonce, HTTPS and RSA/JWKS verification; local protected account mapping, memory-only token session, explicit sign-out. Optional plan grant, explicit account models and Responses requests for 1–100 selected music tracks, or assisted catalogue search without preselection: first prompt only → bounded criteria → local search ≤100 results → separate consent to send reviewed metadata → strict alias proposal → local confirmation for one new playlist. No full catalogue upload, tools, API-key fallback or account history. | Nine local tests including synthetic real RSA signatures/claims, callback and mocked exchange/revocation/model list/Responses, denial, incomplete stream and out-of-scope aliases. 40k synthetic search yielded exactly 24 union matches, blocked broad/empty/invalid queries and left original catalogue unchanged. Actual isolated Qt identity and plan authorization startup/cancellation and default denial, unauthenticated model/selected/catalogue request refusal; local assistant Qt/CLI regressions pass. No live OpenAI registration, model response, plan eligibility or usage verified. See [design and constraints](ROADMAP/SIGN_IN_CHATGPT_FR.md). |
| WapitiFlow album carousel | Original perspective carousel using bounded native album windows, lazy local artwork, mouse/key/direct seek, album open/back and persisted per-section mode. No manual page navigation. | Actual isolated Qt 36k tracks/6k albums, keyboard first/last, 31 rapid seeks, resize, album open/back, mode switch, 6 initially allocated delegates; real virtual pointer seek and eight next actions with seven distinct synthetic cover colors, exact source hashes. First visible ~519 ms and last ~517 ms (poll included), not a physical disk or frame-rate claim. |
| Configurable mosaic and grouped album artwork list | Per-section persisted presentation/columns, size/spacing, sort/group/direction, continuous grouped rows with real left artwork and preserved explicit playlists. Bounded artwork prefetch and stale queue cancellation. | Rust settings/order and actual Qt 32k/8k albums, customization restart, resize/jump, left cover ready and independent Music/All preferences, source bytes unchanged; 36k synthetic customized mosaic with seven original rendered cover colors. Scroll stress benchmark did not demonstrate a speed improvement (see [evidence](ROADMAP/OVERNIGHT_UI_FR.md)). |
| Central playlist browser | Click Playlists in the toolbar or sidebar to browse existing lists, grouped by explicit Genius/recommendation, smart, ordinary (unclassified origins) and folder metadata. Continuous virtual mosaic or persisted list view with up to four real artworks; searchable names and folder/back navigation; bounded summaries. Mix menu opens the same central browser filtered to identified mixes. No new recommendation engine or automatic playlist creation. | Actual isolated Qt 32k metadata/104 entries, exact repeated list order, type groups, local search, folder/back, list preference restart, bounded summary windows and unchanged source hashes. Actual pointer grid/list with seven distinct original synthetic cover colors; prior 13 smart/mix regression passes. See [central playlist browser](ROADMAP/SMART_MIX_MOSAIC_FR.md). |
| WapitiVisual | Four original visual styles reacting exclusively to the current player decoded PCM, bounded FFT, central library pane with separate fullscreen, pause freeze. No microphone, extra decoder, audio recording or new media action. | Actual isolated Qt synthetic diagnostic bands distinguished, four distinct renders, pause, central-to-fullscreen-to-central and close/reopen/hide keep playback unchanged, normal exit; separate standalone rendering also passes. Software Qt render and independently rendered original GLSL under software OpenGL; no graphics hardware/compositor performance guarantee. Reproducible QSB included with [source and build recipe](WAPITIVISUAL.md). |
| Android / Musicolet | Experimental local/mounted folder adapter with selected music, relative M3U8, explicit preview/confirmation and owned subdirectory; separate no-clobber portable folder export for manual transfer | Actual isolated Qt synthetic playlist selection/exclusion, worker and confirmation cancellation, confirmed local A+C copies byte-for-byte, M3U8 A+A, unrelated destination file unchanged; portable local export verified separately with exact checksums and no adoption/deletion. Physical Android, USB-MTP and actual Musicolet acceptance not verified. Actual Qt rejects KIO mtp:/ and remote file authorities before planning, preserves selected tracks/playlists and supports absolute local localhost URI; portable manual transfer remains explicit. |
| CD import | Guarded local CDDA extraction, selected tracks, metadata, MP3/FLAC/ALAC/WAV encoding, atomic album publication, Qt interface, optional exact MusicBrainz Disc ID edition lookup | Actual isolated Qt synthetic TOC mock, metadata/FLAC selection, dry-run, confirmation and worker cancellation, real verified FLAC output/tags. Core synthetic PCM/encoding tests, two official DiscID vectors and mocked edition selection verified in actual Qt; actual physical reader/disc/live lookup not tested. |
| KDE global menu and window integration | Yes: local fallback, Ctrl+M, native compositor moves/resize request | Actual isolated virtual KWin/Wayland app-id/icon and shadow create/unset/create, Global Menu simulated consumer disappearance/reconnection re-exported on the same app (95 labels/callbacks), visible compact 900×600 layout with footer and transparent corners. Actual virtual compositor local close hit and rendered compact minimize/maximize/close/footer pixel check pass; physical Plasma widget/drag and X11 need acceptance |
| USB discovery / model and version | Read-only explicit USB lookup through installed distro tools; no pairing, physical writes or automatic acquisition | Local unavailable/empty/error paths and synthetic model-version gates; no device compatibility claimed |
| Copied Music database / iPad-created playlists | Experimental strict read-only DB/WAL inspection of supported recent schema versions; ordered candidate host comparison, explicit independent-review local playlist import | Synthetic DB/WAL, duplicate/order and unchanged source hashes tested. Device synchronization is not available |
| Optional existing-trust AFC capture laboratory | Separate opt-in example, standard USB AFC read-only, private double-read DB/WAL consistency and schema gate; not in default app | Synthetic transport and linked helper tests; laboratory only, no pairing or media writes |
| Reviewed copied Music playlist → owned experimental ITL | Local-only reviewed import by exact PID/metadata/Track ID into an explicitly owned native ITL; hash-bound transaction and previous revision backup, no overlay-only edit | Synthetic A–B–A, source/backup hashes, stale/collision/ownership checks; arbitrary historical Apple-authored originals remain outside native-write scope; device synchronization is not available |
| iPad → library → iPod route | Copy-only candidate inventory comparison and conflict/size preview; Qt controls are experimental; never a physical commit | Synthetic two-device A–B–A route, missing/duplicate/unmapped candidates and target playlist conflicts; no device compatibility or capacity claimed |
| Device transaction laboratory | Fictional profiles with capacity, data integrity, interruption/recovery, stale-plan checks; synthetic bytes only | Offline synthetic tests; not an Apple protocol or evidence of compatibility |
| Optional classic iPod copied iTunesDB inventory | Separate experimental AGPL Python helper, explicitly provided local copy only; pinned external LGPL pygpod 0.2.3 wheel verified separately and not bundled, no install/device access/hardware signature validation. | Independent synthetic uncompressed iTunesDB versions 25 and 48, IDs and A–B–A, invalid/truncated/unsupported/changed/wrong-parser/confirmation refusal. Does not provide device synchronization or support iPod touch, iPad or iPhone. |
| USB device writing, Apple Music/iPod synchronization | **Not implemented for production** | **Apple-device synchronization is not available.** No device compatibility is claimed. Never erase or reset devices. |
| Public distribution across Linux distributions | Source under AGPLv3-only; no stable binaries | Built on one Linux/Qt toolchain; seven synthetic runtime-advisory fixtures preserve mandatory ABI/QML preflight while reporting optional known plugins/helpers. Portability and packaging on other distributions or actual Plasma/audio hardware not yet certified. |

Public development previews are available from [GitHub Releases](https://github.com/radio0but/Wapititune/releases). No stable release is available. Apple-device synchronization remains planned. Apple Store and Apple account integration are not provided. The opt-in local assistant works offline; Experimental browser sign-in and explicitly scoped plan requests are distinct from the local assistant; live account and inference acceptance remain unverified. Wapititune is the project formerly developed
under the working name RockDock. Internal crate, CLI (`rockdock`),
catalog data fields and existing paths are transitional compatibility names;
they are intentionally retained so existing test catalogs keep working. Keep original libraries, devices and backups
intact. See [ITL master storage design and independent writer experiments](ROADMAP/ITL_MASTER.md)
and [device compatibility gates](DEVICE_SYNC.md).

## First test on another Linux computer

Read [the short companion checklist (French)](scripts/family-test-guide.txt).
Keep the Windows/iTunes VM and devices intact. Export XML, close iTunes, shut
down the VM normally, then make and verify independent copies of the ITL
folder and its referenced music. Never mount a raw disk in both systems at
once. Verify the extracted private bundle's `SHA256SUMS`, then run
`./Wapititune --check-runtime`. If it fails, `./rebuild-native --check` is an
offline preflight only; a native build needs the owner's agreement and an
unused destination. No partial distro upgrade or shared-library substitution.

Choose **Choose an ITL file / Choisir un fichier ITL…** using
`./Wapititune --choose-library`; select the independent historical copy in
read-only mode, with initial path fields blank. Review known Windows/UNC
prefixes against stable, already accessible Linux mount paths. Do not create a
new library from the music folder to recover the old playlists, since scanning
media cannot reconstruct their ordering and identities. Compare against the
same-time XML export; unsupported ITLs require stopping and reviewing an
independent XML import instead. Test playback only on a chosen backed-up local
file, never automatically. Native edits are a separate test on an explicitly
owned independent library (or admitted independent editing copy), not the
historical input. Do not connect either iPod touch or the iPad during this
first session; Apple sync is not yet certified or available for production.

## Direct read-only opening of an existing ITL (experimental)

```sh
rockdock gui "/path/to/iTunes Library.itl"
rockdock gui "/path/to/iTunes"
# CLI with a private derived cache and explicit path mappings:
rockdock direct-itl "/path/to/iTunes Library.itl" /path/to/private-cache --map 'C:/Music=/mnt/music'
```

The native Qt chooser supports direct opening of an ITL or its parent
iTunes folder, with optional explicit Windows-to-Linux path mapping.
No catalog save-file prompt or media scan is required. The ITL is the
authoritative **read-only** input. Wapititune computes a source SHA-256 and
creates or reuses a private disposable index in XDG Cache, keyed by source
bytes, path, mapping rules and index format. The index file is read-only;
catalog mutation and media-staging actions are disabled for direct mode.
When reopening a cached index, the original ITL and saved mapping are
rechecked. If the source has changed, a new derived index is created;
the prior index is not a replacement for the source. No music is copied,
retagged or moved. Open without rules, then use **Fichier → Bibliothèque → Migration ITL historique (lecture seule)** for multi-prefix stat-only review. Each matched target must pass the presence/type/size/collision checks; unmatched groups stay unchanged, and you may continue browsing without associating anything. Confirmation is revision-bound and rechecked. Presence cannot prove the audio identity. See [the historical migration review](ROADMAP/HISTORICAL_MIGRATION_REVIEW_FR.md). A supported source must be stable and regular; the
reader currently gates on the validated **12.10.11.2** version. An intact compressed stream alone is insufficient: mandatory primary datasets and declared MSDH counts must agree, and a provably undercounted well-framed known record is rejected. A structurally complete empty library still opens. Cache format v5 prevents reuse of earlier derived indexes. Other versions are diagnostic-only; previously tolerated unknown padding and compressed trailing data are not newly certified. Compare a same-time XML export and independent counts before migration. If the ITL is refused, the native Qt dialog distinguishes a numeric unverified version, invalid header or unsupported structure and offers an explicit XML file chooser. Cancel leaves the prior catalogue unchanged; no conversion, replacement or automatic fallback occurs. Ordinary access, cache and mapping failures keep their ordinary diagnostics.

Verified private native Qt measurements, source hashes unchanged:

| Input | First populated rendered frame, cold process launch | Reopen with existing index |
|---|---:|---:|
| Genuine iTunes 19-track laboratory library | 0.897 s | 1.103 s |
| Fabricated 40,000-track ITL, 40,001 playlist occurrences | 2.841 s | 1.003 s |

The same 40k fabricated source with explicit paths mapped indexed in
2.088 s from the CLI; unchanged hash-cache reuse took 28 ms. Qt first
rendered frame was 2.088 s cold or 0.169 s cached after backend startup.
Actual native playlist selection preserved A–B–A repeats and ordered
items in the first page; no physical media was read. These are isolated
metadata benchmarks, not a performance or compatibility claim for every
real ITL, especially a long-maintained historic library. Real device sync and full historical fidelity remain separate acceptance
gates. Direct historical consultation cannot write. Experimental ordinary
native edits are available only on independently owned libraries that meet
the version and ownership gates described below.

## Add tracks to an existing owned editable ITL (experimental)

The **Ajouter des fichiers… / Ajouter un dossier…** menus and local drag/drop
can append references to a library that Wapititune generated and marked as
editable, or to a separately admitted independent test copy. Historical and
unowned ITL sources remain read-only. The active index must have no Windows
path mapping; the existing library and native records otherwise retain their
persistent IDs and original track/order metadata. A revision hash and marker
are checked before and after scanning, and the previous ITL is preserved by
the existing atomic backup transaction. Old native track records and ordinary
playlist records are verified unchanged byte-for-byte; the three constructor
system lists keep their previous occurrence records and gain only new ones.
Unsupported native formats, ambiguous references, invalid ownership or stale
revisions are rejected instead of rewriting the library. Repeated paths are
reported/skipped; same-size historical references without source fingerprints
are not certified unchanged. New references are independently read back;
no-op additions do not rewrite the ITL or create a backup. In reference mode, no media data is
modified, copied or moved.

**Copy/organize preference is not silently ignored.** For an owned native ITL,
file/folder/drop append can explicitly select copied-and-organized media or
reference in place. Copies require a dedicated media root **outside** the
recorded ITL management directory; an in-directory root is refused because
genuine iTunes may relocate those absolute references when opening the ITL.
A sibling directory is a safe example. The app does not relocate the management
URI or silently change existing preferences. Originals are never moved,
modified or deleted. Copied files use a distinct `Ajouts-ITL` batch layout,
verify exact SHA-256 and source identity, and publish before atomic ITL commit
with a private immutable content-addressed provenance sidecar and schema2
owner marker. A duplicate with verified bytes is a no-op. If commit outcome
is uncertain, copied data is retained for review, not blindly deleted.
A managed copy's physical embedded artwork is deliberately not rewritten
because doing so would invalidate the byte-provenance ledger; ordinary
reference files still support the explicit guarded artwork operation.
The first fill of a Wapititune-owned empty library also offers the same explicit reference or organized-copy choice after selecting the source. The external-root guard applies; no media copy or preference change happens before confirmation. Remember is saved only after a successful atomic master commit. Copy-organize functionality for legacy catalogs remains separate.

Validation: synthetic native constructor tests cover two successive appends,
existing track/list PIDs and A–B–A occurrence order, duplicate/no-op, cancellation,
unsupported selections, stale ownership and original silence-file SHA/bytes.
A genuine isolated iTunes Legacy 12.10.11.2 re-export of a synthetic four-track
base plus two successive two-track additions preserved all eight persistent
track IDs and the library ID, twenty projected metadata categories (including
normalized locations), and all thirteen common playlist PIDs and ordered
member PIDs, including two repeated three-item ordinary lists. iTunes
renumbered transient numeric track IDs, omitted three empty internal system
categories, and exported Date Added five hours ahead in the same Wine-timezone
scenario. These are known limitations, not adjustments or a historic-library
compatibility claim. The actual native Qt reference and organized-copy append smokes passed on synthetic media. The native organized-copy genuine iTunes oracle retained four persistent IDs, twenty normalized fields, two copied and two original absolute paths, and repeated playlist order. In-directory management-root references were deliberately excluded after a controlled relocation observation.

## Create a new experimental ITL from a music folder

On normal first launch Wapititune creates an empty
`Wapititune/Wapititune Library.itl` in the localized XDG Music directory,
or opens the existing library without overwriting it. Choose **Ajouter votre
musique…**, select the source, confirm, and scan. The default location is
automatic; **Autre emplacement…** is optional. Ctrl/Shift or
`rockdock gui --choose-library` opens the alternate library chooser (which
also supports earlier SQLite previews). The only existing ITL eligible for
the first fill is an exact Wapititune-generated empty candidate with matching
identity and hash. The first fill is staged and atomically exchanged, retaining
the identical original empty ITL as a separate hidden backup and the same
library persistent ID. No other ITL is overwritten. The explicit first-fill
choice is reference in place (recommended for an existing shared music disk)
or organized copy into a new external media root, outside the ITL management
directory, after confirmation. Neither mode moves or modifies originals. The
Remember choice is saved only after a successful atomic commit. There is no
automatic playback. During the scan an explicitly marked disposable preview
lets you browse recognized tracks/albums and deliberately play an inspected
local file.
The scan reports progress and cancellation before publication; an existing ITL
is never overwritten. Recognized but unvalidated formats block creation with
counts. Scanner failures and omitted metadata fields are reported separately,
so a generated preview must not be assumed to contain every original item.
A later large genuine-iTunes metadata round-trip exposed a shared string
table that the first independent constructor had numbered separately. The
corrected constructor uses shared native artist/album-artist/composer and
album/association intern tables and album-artist reference graph. A separate,
version-gated repair can produce a new copy of a known generated candidate
without rescanning media or changing its library/track/playlist identities
or projected metadata. A private real-sized 32,755-track candidate was
independently exported by genuine iTunes: 32,755 track PIDs, locations, titles,
artists, albums, album artists, genres, composers, kinds and numeric fields
matched. The 11 exported system playlist PIDs and memberships matched; three
empty internal categories were omitted. Native XML normalized whitespace or
truncated 69 comments and replaced invalid XML control characters in five;
the original comment strings remain in the ITL. Date Added export differs
by five hours in the tested Wine timezone. Neither issue was arbitrarily
rewritten. Earlier generated candidates are not fully interoperable until
repaired; do not overwrite original libraries.
The current laboratory scope validates MP3, AAC/ALAC in MP4, FLAC, WAV, AIFF,
Vorbis and Opus metadata records, not all possible containers or codec variants.
No arbitrary ITL version or native playback promise is made. The new independent populated file receives an exact hash/PID ownership marker after verified creation. Supported ordinary playlist, metadata and reference append operations then use the native ITL transaction and preserve previous revision backups. Its disposable search index remains read-only and is never the master. Earlier/arbitrary iTunes ITLs remain read-only unless an independently generated graph is explicitly adopted as a NEW editing copy. Both the initial owned-empty fill and later owned native additions support optional organized-copy external media root with explicit confirmation and exact provenance; reference mode remains the safe default. Actual Apple device writing remains blocked. For scripted tests only:

```sh
rockdock create-itl-experimental SOURCE_MUSIC_FOLDER NEW_SEPARATE_FOLDER/library.itl
```

### Desktop presentation and album artwork

The Qt window uses native compositor moves/resizes, rounded alpha corners
when windowed, square corners when maximized, and explicit work-area sizing
and footer height. If KF6 KWindowSystem development files are available,
the build also uses its public compositor shadow API; otherwise an unobtrusive
palette outline is used. Set `WAPITITUNE_KDE_SHADOW=0` to build without this
optional dependency. The Wayland desktop-file app ID is
`io.github.radio0but.Wapititune`; the original SVG and matching freedesktop
entry are provided as resources and included in private test bundles. They
are not automatically installed into a user's desktop environment.

Album thumbnails use a bounded queue, visible-tile retries and a bounded
128-entry recency cache; resolved missing images are distinct from unattempted
requests. If a representative track has no cover, the album view may check
up to 12 additional tracks from the exact same identified album/album artist,
without scanning the whole collection. Unknown albums are never combined.
Embedded valid JPEG/PNG and local named sidecar images are read without
modification. A separate explicitly confirmed single-file MP3/FLAC artwork
replacement is available for selected local writable sources, with exact backup
and verified unchanged audio payload; owned native ITL authority is revalidated.
Synthetic Rust and actual isolated Qt tests passed. This does not edit a
historical read-only ITL or bulk-update albums; physical embedded artwork changes are refused for ledger-bound native managed copies to preserve byte provenance. For exact version-gated iTunes 12.10.11.2 local `.itc2` artwork cache files, a bounded read-only decoder matches the library and track persistent IDs and exact cache path. Actual isolated virtual Qt grid displayed four distinct recovered cache-only album covers (including asymmetric orientation) while unrelated blank albums stayed blank; all nine synthetic sources were byte-identical. It is a fallback after embedded and sidecar artwork; other cache layouts, older versions and downloaded/Store cache are unverified.

## Existing iTunes folders and future ITL storage

Read-only structural inspection is now available as a CLI preview:

```sh
rockdock inspect-itunes-folder /path/to/iTunes
rockdock proposed-library-folder
```

The inspector recognizes iTunes Library.itl (including legacy names),
optional XML exports, iTunes Media/iTunes Music, Album Artwork, Previous
iTunes Libraries, Extras/Genius database files and preferences/state files.
It reports ambiguous libraries and linked folders without following links,
does not enter artist/album media directories, and preserves unknown files.
It does not load or modify a real library or validate its ITL contents.
The default-path proposal resolves the XDG Music directory and appends
`Wapititune` (e.g. `~/Musique/Wapititune` on localized KDE); it creates
nothing. Future ITL management files should live there for newly created
libraries, while original media stay in their existing locations by
default. An existing iTunes folder can be selected in place, including
a mounted external drive. Copying media is always an explicit option.
Playlists are logical records inside the ITL, not artist/album folders.

Two synthetic hierarchy/default-path tests passed, and CLI preview
recognized a genuine isolated iTunes directory. A production ITL master
and complete creation are still unverified and the current SQLite
catalog remains intact.

## Native Rust engine (new)

Rust 1.92+, Cargo, system libxml2 and SQLite development linker libraries are required. The production engine is in `src/`. Local media access is available; real device synchronization is not implemented. The native command parses an XML
export and preserves its typed metadata and playlist ordering; `--json`
returns the original metadata structure, rather than the Python normalized
report. Binary plist is not yet ported. Explicit legacy ITL path mapping is available.

```sh
cargo test --offline -j1
cargo run --offline -- import-xml tests/fixtures/native.xml
cargo run --offline -- import-xml tests/fixtures/native.xml --json
cargo run --offline -- cache-build tests/fixtures/native.xml /tmp/rockdock-new.sqlite
cargo run --offline -- cache-page /tmp/rockdock-new.sqlite Rock
```

Offline commands require existing cached dependencies. Standard Cargo
commands can be used on a machine where dependency fetching is approved.
Benchmarks are documented below. Do not infer hardware- or device-specific performance from synthetic data. See the native architecture in ARCHITECTURE.md and the [Apple device workflow, support evidence and release gates](DEVICE_SYNC.md). The new SQLite cache is indexed for opening the first page without reparsing a large library; it is not a verified ITL implementation.

## Try the Python reference on Linux

Requires Python 3.10+; no runtime dependencies and no installation is needed.

Export a copy of the library as XML from iTunes using File → Library → Export
Library. The export contains library metadata, not the media itself. Keep the
original database and media backed up. Then run from this checkout:

```sh
python3 -m rockdock import-xml /path/to/Library.xml
python3 -m rockdock import-xml /path/to/Library.xml \
  --map 'C:/Users/Example/Music=/mnt/music' --json
python3 -m unittest discover -s tests -v
```

The report preserves source track and playlist IDs, persistent IDs, playlist
folder hierarchy, original item order (including repeated tracks), ratings,
play counts, dates, track metadata and unknown plist fields. Dates and binary
data are represented by tagged JSON objects. Smart playlist criteria are
retained as data; rules are not interpreted. Broken references are reported
rather than silently removed. No URI is fetched; a mapped Linux media path is
only a logical path, not a verified existing file. Windows paths and UNC
shares require explicit mappings to Linux; a native absolute Linux path can
be reported directly. Nothing is copied or modified.

See [ARCHITECTURE.md](ARCHITECTURE.md) for the compatibility roadmap.

## Native Qt6 desktop (Rust, production direction)

Qt is the long-term desktop interface on KDE. The native
frontend uses [CXX-Qt](https://github.com/KDAB/cxx-qt) and Qt Quick/QML,
calling the same Rust library, folder scanner and SQLite catalog directly;
no Python runtime, browser engine or separate database engine.

With Qt6 SDK (Core, Gui, QML, Quick, Quick Controls, Dialogs), qmake,
a C++ toolchain and Rust already installed:

```sh
cd qt-desktop
QMAKE=qmake6 RUSTFLAGS="-C link-arg=-fuse-ld=lld" cargo build -j1
target/debug/rockdock-qt
# Or open an existing catalog directly:
target/debug/rockdock-qt /path/to/catalog.sqlite
```

From the repository's compiled core CLI, `rockdock gui [catalog.sqlite]`
launches the available native Qt executable. The Qt GUI includes **Importer
un dossier…**, XML import/export, real metadata table/search, bounded pages,
playlists, local device-bridge preview, background import with progress and
cooperative cancellation. It has familiar menu and toolbar locations,
preferences categories, local playback with queue/shuffle/repeat, catalog-only
metadata editing, read-only USB discovery and an explicitly separate device
simulation/preview. Real device writing/sync and unsupported media controls
remain disabled. No fabricated device, Apple account, Store or cloud functionality.

The desktop window uses its own compact transport bar instead of additional
server decorations. Drag empty toolbar space to move through the compositor;
window buttons reduce, maximize/restore and close, and the outer edges/corners
request native system resizing. The transport controls keep their own events.
**KDE Plasma global menu:** RockDock exposes the same application actions
through Qt's native D-Bus menu when the global-menu registrar and KDE consumer
are available. The local bar is hidden in automatic mode only after Qt exports
its own menu; if that consumer disappears, the local bar returns. Press
**Ctrl+M** to show/hide the in-window bar, even while it is hidden, or use
**Affichage → Menus automatiques (Plasma)** to restore automatic mode.
A recovery button is available if no global menu can be confirmed. The manual
override lasts for this session. Qt may need a restart when the global menu
widget is first added. Wayland publication, full D-Bus menu layout/action
activation and service-loss fallback were tested on an isolated virtual KWin
session with a simulated registrar; the user's physical Plasma widget and
X11 still require acceptance testing.

Drag local audio files, folders, or a mixture from the desktop file manager
onto the library's media pane. The current File preferences apply:
reference existing files or stage and verify organized copies. A folder is
recursive, duplicate references are skipped, and the source drop is always
accepted as copy (never move). Hover alone does not start an import. The
folder-picker confirmation shows the exact absolute source, allows direct
path editing, and offers the browsed directory or its parent; this avoids
accidentally importing the first highlighted child. To run the native
regressions:

```sh
python3 qt-desktop/tests/folder_source_choice.py
python3 qt-desktop/tests/external_drop.py
```

Run a repeatable native Qt integration smoke after building:

```sh
python3 qt-desktop/tests/smoke.py
python3 qt-desktop/tests/global_menu.py
# Optional: private KWin and simulated registrar (dbus-python + PyGObject)
python3 qt-desktop/tests/global_menu.py --wayland
```

This test uses generated silence WAVs with fictional local metadata, runs
the actual Qt renderer offscreen, waits for the Rust worker and checks the
SQLite catalog, source bytes and genuine frame capture. Qt6 6.12.1 / CXX-Qt
0.10 was verified locally. Existing GTK4/PyQt5 implementations are UX/history
references, not alternative production targets. The previous GTK feature
remains temporarily available as `rockdock gui-gtk-reference` when built
with `--features gtk4`; it is not the recommended GUI.

## Recommended local playlists (Genius-inspired)

Select a song and use **Fichier → Nouveau → Liste de morceaux similaires**
(also in Morceau and the context menu). This follows the observed
iTunes Legacy File/New workflow, without requiring an Apple account.
For an owned experimental ITL, the seed creates an ordinary native
playlist using local metadata; this playlist persists in the ITL.
The older editable SQLite catalog also supplies distinct star styling,
recommendation source, maximum size (25, 50, 75 or 100), and **Actualiser**.
Refresh in that catalog explicitly replaces only local playlist membership,
adds an undoable revision and never starts a network request.
**Options des recommandations…** keeps preview and network settings
separate. Owned native ITL recording IDs are stored in a separate private
verified identity registry; recommendation-specific native refresh settings
are not stored in the ITL.

Offline fallback uses shared genre, artist and era, deterministic artist
diversity, repeated artist/title avoidance for variety (not identity), and
excludes known sub-30-second interludes for a seed of normal duration;
unknown durations remain eligible. Metadata scores are not a community
similarity metric or acoustic analysis. No music is copied, downloaded,
deleted or played.

In a compatible editable legacy or owned native ITL catalog, optional **Utiliser ListenBrainz…** asks for one explicit request. Only the
selected song's canonical MusicBrainz recording UUID is sent to the public
[ListenBrainz Labs Similar Recordings JSON API](https://labs.api.listenbrainz.org/similar-recordings).
There is no account, scrobbling, fingerprinting, library upload, listening
history upload or automatic request. The optional installed curl HTTPS client
uses a fixed origin, disabled custom curl settings, bounded timeout/response,
no redirects, no automatic retries and honors rate limits. The local cache
stores normalized MBID/score results and timestamp only (at most 1,000 seeds).
The service is experimental and can change; offline mode remains independent.
[ListenBrainz's data policy](https://listenbrainz.org/data/) publishes listen
data under CC0; we use the public recommendation endpoint, not music/audio.

The native importer captures MusicBrainz recording IDs from compatible file
tags (including Picard), without confusing them with release-track or album
IDs. Older iTunes XML/ITL libraries and previously imported folders may lack
these IDs; RockDock never guesses an identity based on a title. Use the manual
**Associer un MBID…** after independently identifying the exact recording;
the association is a reversible legacy catalogue metadata edit, or a private
native identity-registry entry; the native master and media are unchanged. An optional
**Rechercher cet enregistrement sur MusicBrainz…** shows exactly the selected
song's title, artist and album and requests a separate confirmation before
one metadata search. The user selects and verifies a candidate; there is no
automatic MBID association, even for same-title candidates. This is a
non-commercial personal-use lookup under the [MusicBrainz API policy](https://musicbrainz.org/doc/MusicBrainz_API);
the server can rate-limit or return unavailable, and manual association
remains usable. The public test for this separate lookup received a service
limit/unavailability response; actual success still needs live validation.
Only exact matching
MBIDs from available local files enter a ListenBrainz-ranked list; ambiguous
recording versions are skipped and counted. The number of locally tagged
tracks is visible in the preview. A future optional local tag index refresh can accelerate older catalogues,
without bulk network requests. Review of strict title+artist+release candidates
with manual confirmation is also planned: approximate identity is never
inserted into a community-ranked playlist automatically. The existing 31,996
track test catalogue had no imported MBIDs; it therefore uses local metadata
until IDs are imported or verified, not a claim of 31,996 resolved recordings.

Native CLI and regression:
```sh
rockdock recommendations BASE.sqlite ID             # strictly offline
rockdock recommendations BASE.sqlite ID --online    # explicit one recording query
rockdock recording-search BASE.sqlite ID --online   # explicit title, artist, album lookup
python3 qt-desktop/tests/recommendations.py
```
The real endpoint was confirmed with the provider's public example MBID and
silent synthetic media only. Mocked error/429, exact ID mapping, ambiguous
copies, missing local files, offline cache and ordered editable playlists are
tested. No affiliation with Apple, and no claim of Apple Genius equivalence.

## Local optimized test bundle (no installation or publication)

Use the existing local build toolchain and cached dependencies only:

```sh
export CARGO_NET_OFFLINE=true CARGO_BUILD_JOBS=1
cargo build --release --offline -j1
(cd qt-desktop && QMAKE=qmake6 RUSTFLAGS="-C link-arg=-fuse-ld=lld" cargo build --release --offline -j1)
python3 scripts/package-local-preview.py /absolute/new/preview-directory --build-commit "$(git rev-parse HEAD)"
```

The package contains a relative-path launcher `./Wapititune` and both native
optimized binaries, AGPL source archive/license, Cargo third-party notices and
lock-checksum-verified cached archives for active build dependencies, a runtime
dependency report, and SHA-256 manifest. The bundle includes only the public sparse-index metadata for locked crate names
and additional checksum-verified resolver archives. Both lockfiles were resolved
in a fresh offline Cargo home. System Qt/SDK and compiler are not bundled; this
is not a complete standalone build environment. On the intended Linux PC, run
`./rebuild-native --check` to verify the prerequisites and offline resolution, then
`./rebuild-native --build NEW_DIRECTORY` to compile a native private copy with the
local Qt6 SDK. The script never installs a system package, fetches online, or
modifies media/device data. A full target build and device acceptance still need testing. It never installs system
packages, bundles private catalogs/media or publishes a release. It uses
the host-installed Qt and dynamic libraries, so its Linux distribution
compatibility must be tested on the target machine; it is **not** a universal
static Linux build. The source archive is a tracked Git snapshot, not an
archive of the development or music folders.

Run `./Wapititune --check-runtime` before opening the library, then start
`./Wapititune [path/to/COPY.itl]` or `./Wapititune --choose-library`; maintain original iTunes
library and VM. For a copied ITL, prefer corresponding original XML for full
metadata and date fidelity; see DEVICE_SYNC.md. No physical synchronization.

An optional genuine release smoke uses bubblewrap to exclude home folders,
media mounts, the desktop session, physical USB and network. Supply only a
previously authorized **copy** of an ITL; the copied metadata and new catalog
are verified by SHA-256 and a read-only ITL index is opened in the native Qt window offscreen:

```sh
python3 scripts/test-local-preview.py /path/to/preview /path/to/COPY.itl --expected-tracks 19
```

A captured screenshot may show private metadata and must not be shared
publicly without authorization; no screenshot is retained by default.

## Desktop UX reference (Python/PyQt5)

The original interface is preserved as the interaction/layout reference for a native Rust GUI. If PyQt5 is already available on your Linux system, launch the graphical
prototype with `python3 -m rockdock gui`. It opens with a fictional rock
music library (metadata only). Import an XML/plist export using the File menu,
browse tracks, artists, albums and nested playlists, search and sort by
metadata. Playback and device synchronization remain deliberately disabled.
No installation is required for the CLI.

## Credits

Wapititune was conceptualized by Marc-André Legault and developed with
assistance from OpenAI AI tools: ChatGPT, Codex and Dot. Wapititune is an
independent project, not affiliated with Apple; it does not contain proprietary
Apple code.

## License

GNU Affero General Public License, version 3 only (AGPL-3.0-only). See
[LICENSE](LICENSE). Copyright (C) 2026 Marc-André Legault.

### Offline playlist bridge (synthetic snapshot only)

`bridge-preview` compares a normalized snapshot with the local XML library.
`bridge-import` creates a **new** local SQLite catalog only if the entire
playlist can be resolved. The target device output is a dry-run preview only.

```sh
cargo run --offline -- bridge-preview tests/fixtures/bridge.xml tests/fixtures/bridge.json
cargo run --offline -- bridge-import tests/fixtures/bridge.xml tests/fixtures/bridge.json /tmp/rockdock-bridge-new.sqlite
```

The example uses fictional devices and tracks; it does not claim actual Apple
device support. See [DEVICE_SYNC.md](DEVICE_SYNC.md) for the required real
read-only validation on iPad/iPod touch before any write operation.

### Build a new library from a music folder

No pre-existing iTunes database is required. Import an explicitly selected
directory recursively into a new RockDock SQLite catalog:

```sh
cargo run --offline -- import-folder '/path/to/collection' /path/to/NEW.sqlite
cargo run --offline -- export-xml /path/to/NEW.sqlite /path/to/NEW.xml
```

RockDock reads embedded local metadata via the [Lofty](https://github.com/Serial-ATA/lofty-rs)
Rust tagging library. It reads track title, artist, album, genre, recording
date/year, track/disc numbers, duration, technical properties and location
without writing tags or copying, decoding or playing audio. Recognized file
types include MP3, FLAC, M4A, WAV, AAC, Ogg, Opus, AIFF and several others;
actual format parsing errors are recorded in diagnostics. WAV metadata and
properties were tested with synthetic silence fixtures; the other formats
have not yet been individually validated against a representative corpus.
If no title is stored it uses the filename. Symbolic links are skipped, hard
link aliases are deduplicated; distinct files with equal titles are retained.
Persistent IDs derive from canonical folder and relative paths, so rename or
moving the collection changes identity until a future explicit reconciliation
feature. Distinct byte-identical copies are not merged automatically. The
folder path and metadata are local; there is no network access.

The new SQLite catalog and optional iTunes-style XML export are strictly
new-file-only. They are **not a binary iTunes `.itl` database**. XML
interoperability round-trip through RockDock is tested; import into real
iTunes has not yet been tested. Original files are not modified, copied,
deleted, retagged or fetched.

### Local playback

Select a catalog row and press Play (or double-click) to explicitly open a
local audio file. The native QtMultimedia transport supports play/pause,
previous/next, progress and seeking when supported by the format, and
volume. No media path is opened simply by browsing the table, and remote
URIs, invalid paths and unavailable tracks are refused. The verified
offscreen transport smoke uses **muted generated three-second PCM silence**,
not real musical material:

```sh
ROCKDOCK_QT_PLAYBACK_TEST=1 python3 qt-desktop/tests/smoke.py
```

The integration asserts playback actually advances, pause, seek, volume,
resume and second pause. No real user library or device was used to test.

### Choose whether to reference or copy files

The default is **reference in place**. In Qt, choose Fichier → Ajouter un
dossier à la bibliothèque; choose the mode before importing. Preferences →
Avancé saves the reference/copy preference and chosen media-parent folder
and new media folder name. The application remembers the last opened local
library, allowing the indexed library to open directly on next startup.

Copy mode creates a **new** media directory organized by artist and album,
with collision-safe names; no existing media directory or library is ever
overwritten. The original audio is retained untouched. Space is checked
before copy, each file is copied into private staging and SHA-256 verified,
and the new catalog's paths refer to the verified copies. Cancellation before
publication cleans private staging. If the atomic media-directory publication
succeeds but a conflicting catalog destination appears, the verified copies
are left intact and their location is reported instead of deleting visible
data. The selected folder must be new and outside the original collection.
No automatic moves/deletes. This is not binary ITL generation.

CLI equivalent:

```sh
rockdock import-folder-copy /path/to/source '/path/to/NEW RockDock Media' /path/to/NEW.sqlite
```

Tested on synthetic WAV files only, including identical filenames, byte
verification, duplicate prevention, no-overwrite and cancellation; a real
native Qt managed import also verified all copied bytes and updated catalog
links. Local preferences are stored under the user's XDG config directory.

### Experimental copied ITL import

The original 12.10.11.2 iTunes database should be copied before any test.
The loader accepts the checked envelope version only for import and never
modifies the ITL. Other versions can be probed but are not silently migrated.

```sh
rockdock probe-itl /path/to/COPY.itl
rockdock import-itl-experimental /path/to/COPY.itl /path/to/NEW.sqlite
```

Qt: Fichier → Bibliothèque → Importer une copie ITL (expérimental), then
select a new RockDock library. The optional follow-up location review uses
multiple explicit rules and presence/size checks before association. Unknown
source locations remain unmapped. Legacy CLI --map remains a metadata-only
transformation without presence verification. The catalog has an explicit ITL experimental identity flag that
blocks sync planning until identity fidelity has been proven on a populated
real copy. Actual header/envelope of a genuine empty iTunes 12.10.11.2
library (0 tracks/14 system playlists) tested with source SHA unchanged.
Synthetic populated binary tests cover field extraction, folder/playlist
identity and duplicate member order, malformed lengths/counts, and a
40,000-track unencrypted fixture (debug import/index 1.700 s, cached first
100 rows 5.87 ms, max child RSS ~333 MiB). This does not certify actual real
40k-library fidelity or performance. A real populated copy plus an iTunes
XML export is still required for ground-truth comparison. All ITL tests are
local/offline; no iTunes binary code is included. Parser source attribution
and changes: [vendor/itl-rs/ROCKDOCK.md](vendor/itl-rs/ROCKDOCK.md), MIT.

### Local playback queue

Use Morceau → Lire ensuite or Ajouter à la file d’attente, or the
track's right-click menu. The upper-right queue popover allows moving,
removing, and clearing explicit pending entries. Playback resumes in
the original captured filter/sort/playlist context, even if you browse
another view. Repeat one/all is supported; shuffle remains disabled.
The catalog is read in bounded pages. Queue/history are for the current
session; changing libraries stops playback and clears them.
The muted silent fixture tests include automatic media-end transitions.

```sh
ROCKDOCK_QT_CAPTURE_MODE=queue-auto python3 qt-desktop/tests/smoke.py
ROCKDOCK_QT_CAPTURE_MODE=queue-pages python3 qt-desktop/tests/smoke.py
```

### Shuffle and repeat

The toolbar and **Contrôles → Lecture aléatoire** enable shuffle by songs.
RockDock captures the current filtered/sorted selection as ordered occurrence
identities, not the visible 100-row page. The chosen occurrence is first;
every other occurrence in that snapshot is drawn once per cycle. Intentional
duplicate entries in playlists remain distinct. Navigation or playlist edits
do not silently replace an active shuffle snapshot. Manual Up Next additions
and explicit Previous replay take precedence; repeat one repeats the same
track on automatic media end without consuming the next shuffled occurrence.
Repeat all reshuffles after the cycle ends, avoiding an immediate identical
track at the boundary when another exists. Shuffle-by-album remains disabled.

Only identities/permutation are kept in memory (up to 200,000 occurrences);
the next 12 rows are loaded by indexed ID, preserving order and duplicates.
Turning shuffle off resumes the corresponding sequential page if the captured
row still matches, otherwise does not guess. A missing media file stops at
that occurrence and reports the error; manual Next continues.

Synthetic 40,000-entry playlist on the development machine: single snapshot
28.07 ms, shuffle 3.87 ms (including clone in benchmark), 12-row preview 0.45 ms.
Native Qt tests cover two pages, manual queue priority, full cycle uniqueness,
repeat-all, duplicate playlist entries, sequential resume and automatic real
media-end transitions with muted silent WAV fixtures. No device writes or
physical sync are involved.

```sh
ROCKDOCK_QT_CAPTURE_MODE=shuffle-pages python3 qt-desktop/tests/smoke.py
ROCKDOCK_QT_CAPTURE_MODE=shuffle-repeat python3 qt-desktop/tests/smoke.py
ROCKDOCK_QT_CAPTURE_MODE=shuffle-auto python3 qt-desktop/tests/smoke.py
```

### Relocating historical iTunes media references

After importing an XML or experimental ITL **copy** into a new catalog,
choose **Fichier → Bibliothèque → Associer les emplacements des morceaux…**.
The ITL import offers this review directly. RockDock shows source drive/share
groups (C:/, D:/, Z:/, UNC) and up to 32 explicit prefix-to-local-folder
rules. Nothing searches the disk recursively or opens music. The longest
component-boundary prefix wins; Windows/UNC prefixes are case-insensitive,
while Linux filenames remain exact (no guessing about relative spelling,
case or accents). URI escapes are decoded for display and safely re-encoded.

Click **Prévisualiser** to see present, missing, unassociated, unsafe,
ambiguous, conflicting and size-mismatching references. Presence and size
(when available) are stat-based, not proof of media content. Equal-specificity
rules that disagree and collisions between different original paths block the
whole application. Intentional duplicate references to the same logical
source are preserved. Existing managed copies are protected. Only eligible
present regular canonical local files are associated, and replacing an
already accessible reference requires an additional explicit check.
Missing or incompatible targets remain unchanged. The review keeps invalid-rule
errors inline, supports keyboard traversal and Escape, and provides explicit
local clipboard buttons for the selected source/target path. Nothing copies
paths automatically.

The preview token binds library identity, catalog inode, rules, reference
state and candidate stat fingerprints. The write transaction recalculates,
checks token and revalidates destinations before commit, retains original
URI, invalidates stale file fingerprints, and changes only copied catalog
location fields. Cancellation rolls back. **Annuler dernière association…**
restores just that batch's prior path fields while preserving newer metadata
edits; unexpected concurrent location changes block undo. No metadata history
is silently rewritten. The bounded preview displays up to 200 rows (issues
first); export creates a new 0600 JSON report atomically, containing the full
review, paths and rules. Treat it as private. Review is bounded to 200,000
tracks and 64 MiB of extracted path bytes.

CLI equivalents using a UTF-8 JSON array such as
`[{"source":"C:/Music","destination":"/home/example/Musique"}]`:

```sh
rockdock preview-locations CATALOG.sqlite RULES.json
rockdock export-location-report CATALOG.sqlite RULES.json PREVIEW_TOKEN NEW_REPORT.json
rockdock apply-locations CATALOG.sqlite RULES.json PREVIEW_TOKEN
rockdock last-location-association CATALOG.sqlite
rockdock undo-location-association CATALOG.sqlite BATCH_ID
```

Add `--replace-existing` only after the preview explicitly identifies
already-accessible references to change. Older import CLI `--map` remains
a metadata-only compatibility transformation and does **not** validate
presence; use the new review for supervised migrations.

A genuine copied iTunes 19-track fixture, isolated with no home directory,
device or network: 19 Z:/ references first unassociated, then 19 deliberately
missing destinations, apply refused, ITL and catalog hashes unchanged. The
native Qt smoke uses fictional presence sentinel files (not music), rules
for two drives, a size mismatch, missing/remote references and blocked
ambiguity; actual clicks associate two and undo them, leaving the other five
intact. In the synthetic 40k historical path benchmark, review 0.934 s
without rules, 1.375 s with explicit missing destinations (unoptimized test
build; no extrapolation to a real media disk).

Select one track and use **Morceau / clic droit → Afficher dans l’explorateur
de fichiers**. The app validates the exact regular local file URI and
requests FileManager1 ShowItems asynchronously (KDE and other compatible
file managers), or opens its containing folder if that interface is absent.
A private D-Bus receiver smoke verifies the requested single selected URI;
the actual user's file manager is not launched by tests.

```sh
python3 qt-desktop/tests/location_mapping.py
python3 scripts/test-legacy-location.py /path/to/COPY.itl --expected-tracks 19
python3 scripts/test-family-migration.py /path/to/COPY.itl /path/to/COPY.xml /path/to/PLAYLIST.xml --expected-tracks 19
python3 qt-desktop/tests/reveal_directory.py
cargo test --offline -j1 --test bench_library benchmark_40k_location_mapping -- --ignored --nocapture
```

### Optional manual resume

In **Édition → Préférences → Lecture**, "Mémoriser la position du dernier
morceau" is off by default. When enabled, pause/periodic playback/close save
a local single-track bookmark in private app settings. It is bound to the
catalog path, library identity, track ID/PID, referenced location and duration.
The app still opens stopped with an empty player source; only the explicit
**Contrôles → Reprendre le dernier morceau** action opens and seeks the
selected local file. It does not restore an old queue or auto-play. Unknown or
changed catalog references are rejected; normal local file validation still
applies. Disabling the preference clears the bookmark. No tags or media edits.

```sh
python3 qt-desktop/tests/resume_bookmark.py
```

This verifies two separate native Qt processes, an actual paused position,
stopped startup and explicit resume on muted silent synthetic WAV; original
source and catalog bytes are unchanged.

### Fast add-only folder imports

Adding a folder to an existing library first reads existing file references, then
checks inode/device, size and nanosecond modification/change times. Already known
files are not opened or parsed. A changed reference is reported and its local
metadata is retained, never silently overwritten. Old catalogs without a reliable
fingerprint are counted separately as unverified; size changes can still be
reported. This is a stat-based cache, not a content hash or a full source
reconciliation. A checked transaction verifies catalog identity and that all
pre-skipped references still exist before adding new rows. Initial imports still
read metadata; refresh of existing tags is an explicit future workflow.

A warm-cache synthetic benchmark of 4,000 silent WAV files on the development
machine measured a full repeated scan at 0.288 s and reference snapshot+skip
at 0.061 s (4.69×); no extrapolation to the user's HDD or real collection.

```sh
cargo test --offline -j1 --test folder benchmark_incremental_reference_scan -- --ignored --nocapture
python3 qt-desktop/tests/append_incremental.py
```

### Organized copies when adding to an existing library

**Fichier → Ajouter un fichier/dossier** follows the current Files preference,
with an explicit choice between references in place and organized copies.
In copy mode only newly discovered files are copied, into a fresh
`RockDock Media/Ajouts/Lot-…/Artiste/Album` batch (custom media directory
supported). Original locations and fingerprints are recorded, so repeated
adds of the same source do not duplicate tracks even if switching to reference
mode. No content deduplication of unrelated filenames is assumed.

The staging folder is private, with available-space preflight, source stat
checks, exclusive filenames, byte-for-byte SHA-256 verification and atomic
no-replace publication. The catalog transaction commits after publication.
On cancellation before publication no new catalog rows or copies remain;
on a database commit error RockDock withdraws an unchanged published batch.
Externally changed batches are retained and reported rather than recursively
removed. The original files and existing library tracks/playlists are never
overwritten. A process kill or power loss between filesystem publication and
SQLite commit may leave a complete unreferenced batch, not broken links;
RockDock does not automatically delete such recovery folders. The operation
is supported on Linux filesystems with atomic no-replace rename.

```sh
rockdock append-folder-copy CATALOG.sqlite SOURCE MEDIA_ROOT
rockdock append-files-copy CATALOG.sqlite MEDIA_ROOT FILE...
python3 qt-desktop/tests/append_managed.py
```

### Multiple libraries

RockDock reopens the last selected local music catalog by default. Choose
**Fichier → Bibliothèque → Changer de bibliothèque…** or launch:

```sh
rockdock gui --choose-library
```

Hold **Ctrl** at startup (Shift also works for previous users) to request the
chooser. RockDock checks before launch and briefly when the new window first
receives focus; on Wayland global pre-focus modifier state is intentionally
not guaranteed by the compositor. The explicit terminal command and menu
remain available. Cancelling preserves the current library or reopens the
previous default if startup had skipped it.
The chooser remembers up to twelve recently opened paths and their independent
display names. Missing catalog paths are disabled. Existing catalogs can be
opened, or a new catalog can be created empty, from a local music folder, XML or
an experimental copied ITL. A successful change never modifies the previous
catalog. Create an empty library from CLI with:

```sh
rockdock create-library '/path/to/NEW.sqlite' 'My library'
```

The new library has independent random persistent IDs and a protected empty
master list, supports add-only media references, and can be exported to a new XML.
No binary ITL writing, no Apple account or physical synchronization.

### Listes intelligentes locales / Local smart playlists

Fichier → Nouveau → Liste intelligente : combine 1–20 predicates with all/any.
Text contains/equals supports title, artist, album, genre and composer (ASCII
case-insensitive comparison; accents are not normalized). Year, rating 0–100
and play count support equality, minimum and maximum; a missing year never
matches a numeric predicate, absent ratings and counts are zero. Membership is
computed from local metadata. Rule edits are reversible. XML export includes
the computed playlist and namespaced RockDock rule metadata, **not native
iTunes Smart Criteria**. Existing unknown imported smart rules remain protected. Historical smart/Genius lists display stored membership and a read-only notice; Apple rules are retained as opaque data when present, never reinterpreted or recalculated. Native owned verified static smart lists are explicitly marked frozen. XML export warns that iTunes reimport/recalculation is not established for these rules, while preserving supplied rule data, identities and materialized order.

### Standalone playlist XML exchange

Select a playlist, then File → Library → Export Playlist XML, or use
`rockdock export-playlist CATALOG.sqlite ORDINAL NEW.xml`. Only the selected
playlist and its referenced track records are exported. Source identifiers,
order and deliberate repeated occurrences are preserved, and unresolved
track references block writing a misleading incomplete export. No audio file
is copied or modified. Unknown imported smart criteria remain opaque.

A genuine offline iTunes 12.10.11.2 → RockDock Qt → iTunes roundtrip was verified
with a disposable library and 3 occurrences of 2 tracks: exact track IDs,
persistent IDs and order survived, including the duplicate. RockDock preserved
the original playlist ID and metadata. **iTunes itself created a second
playlist with the same name, new playlist numeric ID and persistent ID**,
so standalone import is not a synchronization or replace operation. The final
copied iTunes library still contained the original 19 tracks. Apple-device synchronization is planned, not available in this version.

Import a standalone XML into an **existing** library through File → Library →
Import Playlist XML. Preview all persistent-ID and metadata matches before
creating a separate local playlist; missing/ambiguous/conflicting matches and
unverified or different library namespaces block import. The same import is
idempotent; a pre-existing different playlist of the same name requires
explicit consent. Source XML, audio and existing track records are unchanged.
CLI: `preview-playlist-import BASE.sqlite LIST.xml`, then
`apply-playlist-import BASE.sqlite LIST.xml REVIEW_TOKEN [--allow-same-name]`.

Search supports multiple metadata words and quoted phrases (e.g.
`"Artist 123" rock` matches the phrase and separate word in searchable metadata,
not a wildcard). The searchable fields are title, artist, album, album artist,
composer, genre, grouping and sort aliases; accents are case-insensitive but
not stripped. A legacy RockDock SQLite can be optimized explicitly via
File → Library → Optimize Search or `rockdock optimize-search BASE.sqlite`;
this changes only the derived catalog index and supports cancellation rollback,
without scanning audio or touching source ITL/XML.

### Remove titles from the library without deleting files

**Morceau → Supprimer de la bibliothèque…** (also right-click, or Delete in
Morceaux) previews a bounded selection of 1–1,000 titles and its exact
occurrence count across imported, local, smart and system lists. Delete in an
editable playlist instead removes the selected occurrence(s) from that list
only; Shift+Delete opens the library-wide confirmation. The preview runs in
the background, and requires explicit confirmation. There is no option to
trash/delete media. Neither the source ITL/XML, original/organized media nor
any Apple device are touched. The running playback scope and manual queue are
reset only after a successful change; cancelling leaves them unchanged.

The local SQLite removal overlay retains the raw track record, persistent ID,
playlist parents and exact occurrence data. Hidden tracks no longer appear
in normal views, search, smart lists, playlist duration/counts, export XML or
local device selection. Missing unrelated entries are not silently dropped.
Remaining visible occurrences retain their raw positions, and group reorder
operates on visible slots without overwriting hidden ones. No removed file is
read for artwork or playback; existing references reserve their paths and
are still deduplicated on add/import. Ambiguous persistent IDs stay ambiguous,
and an older iPad/standalone playlist cannot resurrect a withdrawn track.

**Édition → Annuler le dernier retrait de morceaux…** restores the latest
batch and any surviving stored occurrences, preserving metadata and playlist
edits made afterwards. It does not restore independently deleted playlists.
Further undo can restore earlier batches in reverse order. The confirmation
also states that playback and the queue reset; no autoplay is introduced.
Restore uses a transaction and rejects stale batch identity or an incomplete
history. Removal previews bind catalog inode, library ID, selected raw
records, and affected playlist revisions/occurrences. Cancellation or stale
preview rolls back. The first successful removal upgrades the local catalog
schema to 2 so older desktop releases fail closed rather than silently
showing withdrawn tracks; the new code still opens existing schema-1 catalogs.
Always keep a separate original backup when testing such a development build.

```sh
rockdock preview-track-removal CATALOG.sqlite TRACK_ID [TRACK_ID ...]
rockdock apply-track-removal CATALOG.sqlite PREVIEW_TOKEN TRACK_ID [TRACK_ID ...]
rockdock last-track-removal CATALOG.sqlite
rockdock undo-track-removal CATALOG.sqlite BATCH_ID
cargo test --offline -j1 --test track_removal
python3 qt-desktop/tests/track_removal.py
```

### Inspect duplicate and missing references (read-only)

**Fichier → Bibliothèque → Afficher les doublons…** separates three kinds of
metadata evidence: same valid 16-hex persistent ID (identity collision), same
decoded library reference path (Windows/UNC case folding, POSIX exact case),
and possible matches on nonempty normalized title + artist and known
verified duration. Within each possible group, all durations are within two
seconds of the earliest one; this is a conservative heuristic, not an
exhaustive audio comparison. Different artists/albums/recordings may still
be intentionally distinct. The same track may appear in different groups;
no group implies byte identity or safe deletion.

**Repérer les références introuvables…** is explicitly invoked, not an
automatic background scan at launch. It classifies missing, inaccessible,
legacy Windows/UNC, unsupported / remote, no location, nonregular / linked
paths and size disagreements. It never opens audio content or enumerates
folders: Linux O_PATH pins each parent without following symlinks, then
fstatat inspects only the final named entry without following it. Old or
remote URI references are classified without probing a network destination.
A present file is not proof that its content is correct or playable.

Each review uses a bounded active metadata snapshot (max 200k tracks, 64 MiB
aggregate extracted field bytes, 16 KiB each field), background processing
and cancellation, capped pages of 100 visible rows, a direct page jump and case-insensitive contiguous-text
filter over in-memory metadata (no filesystem work), and releases the report
on dialog close. Refresh explicitly repeats the review. Choose individual
titles, never automatic selection, then **Retirer la sélection…** opens the
separate fresh removal review and its explicit confirmation. Already withdrawn
tracks do not appear in active diagnostics or get re-added. Export creates a
complete **private** JSON report snapshot with paths, IDs and the reasons, mode
0600 and no overwrite, both in Qt and from the CLI:

```sh
rockdock review-library CATALOG.sqlite duplicates [NEW_REPORT.json]
rockdock review-library CATALOG.sqlite locations [NEW_REPORT.json]
cargo test --offline -j1 --test triage
python3 qt-desktop/tests/triage.py
```

A one-off unoptimized debug test on 40,000 synthetic metadata rows (20,000
pairs) measured 556.81 ms duplicate review, 0.85 ms building a 100-row data
page, 35.43 ms filtering 40,000 report rows in memory, and 390.01 ms auditing
20,000 deliberately absent path keys. These
measurements are not a claim about actual media HDDs, actual playback, or
Apple synchronization.
