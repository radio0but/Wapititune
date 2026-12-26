# Local media categories and format boundaries

**Later narrow exception:** [native AAC-LC audiobook profile](NATIVE_AAC_AUDIOBOOK_PROFILE.md) documents the only generalized file-scanning native audiobook subset validated beyond the earlier historical fixture-only tests below. Other native nonmusic writing remains unverified.

This read-only projection separates local references in an existing iTunes library: Music Videos, Movies, TV Shows, other videos, Podcasts, Audiobooks and Books. XML media flags are preferred; some ITL categories are inferred only from the complete system playlist layout already observed in the iTunes 12.10.11 reference. Descriptive Kind and known suffixes are fallback hints. Ambiguous ordinary playlists are not category evidence; an .mp4 suffix by itself is not sufficient to infer video. The raw import remains the evidence. The explicit **Tous les médias** browser and user playlists can contain mixed media. The Music selector (Musique/Morceaux) and sidebar music facets (Albums, Artists, Genres, Composers and Recently Added) use the same existing category predicate to exclude records classified as other media. Playback pages and shuffle inherit the selected music scope; selecting a user playlist retains its original mixed ordered occurrences. The original category inference is unchanged: ambiguous/unknown metadata defaults to music for historic-reference compatibility, which is a heuristic, not proof of codec/playback support. Native IDs, raw records and existing system-list memberships are not edited by these views.

| Format/category | Index/read existing library | Local playback/open | Native ITL creation/sync |
|---|---|---|---|
| MP3, AAC, ALAC, FLAC, WAV, AIFF, Vorbis, Opus | existing audio importer | Qt Multimedia, host codecs | Existing experimental audio-reference ITL constructor; physical device sync unverified |
| Audio books (m4b, explicit XML flag or known system category) | yes, read-only category projection | Qt Multimedia if unprotected and decoder available | narrow experimental AAC-LC M4B native initial/append only; see verified profile above; device sync not validated |
| Local MP4/M4V/MOV/MKV/WebM/AVI etc | yes, existing library references + Kind or unambiguous suffix | Qt Multimedia video output, depends on installed codecs | new video-record constructor and device sync not validated |
| PDF or EPUB | existing local reference; no direct new-folder document import | explicitly open verified local PDF/EPUB signature in system reader, no network URL | book record creation and device sync not validated |
| Protected media | metadata only, where already in library | refused if indicated by protection metadata/kind/suffix; no DRM handling | unsupported |

TV metadata exposed from already decoded ITL fields includes series, episode ID, short/long description and rating. Numeric season/episode order are now verified against the controlled oracle described below. Media references are not copied and source files are not edited. The SQLite query here remains the derived read-only browser cache; ITL is not rewritten. Local playback is not an assurance of Apple device compatibility.

The UI was checked in the actual integrated native Qt build with synthetic local input; see the renderer evidence below. Core tests use synthetic references and document signatures only, and do not establish device pairing or external reader functionality.

Folder audio import now recognizes `.m4b` and `.aifc` suffixes; actual metadata still must parse successfully. The M4B category survives local reference inference by suffix, not an asserted iTunes-native audiobook flag.

Host decoder check (`bash scripts/test-local-media-decoders.sh`): Qt 6.12.1/FFmpeg decoded all 15 synthetic fixtures on Éléonore, 9 audio and 6 video: AAC, AIFF, FLAC, ALAC/M4A, AAC/M4B, MP3, Vorbis/Ogg, Opus, WAV, MPEG-4/AVI, H.264/M4V, VP9/MKV, H.264/MOV, H.264/MP4, VP9/WebM. Each generated video produced 6 frames and each audio produced nonempty buffers. There was no audio output device or window. VP9 hardware setup warned about the tiny 96×64 fixture and fell back successfully. This is host decoder evidence only, not full GUI playback or Apple-device compatibility.

Focused Rust regressions: 28 library unit tests passed (one optional profile ignored), 9 ITL tests passed (genuine-fixture-dependent tests are conditional), 2 media category tests passed, 7 sorting tests passed. The native integrated build is tested using `python3 scripts/test-media-category-gui.py /path/to/rockdock /path/to/rockdock-qt --capture /new/test-video.png`. It uses a private bubblewrap namespace, Qt offscreen/software, no physical audio device mounted, no user media, and verifies movie category + VideoOutput frame dimensions, audiobook category + playback, PDF reference guard (does not launch external reader), unchanged input hashes. The offscreen software path verifies decoder dispatch/position and guard behavior, not actual visual pixels. Add `--virtual-wayland` to require a rendered blue test video frame.

## Genuine iTunes 12.10.11.2 synthetic media oracle

A second evidence pass ran iTunes under Wine in a separate disposable prefix, virtual Wayland/Xwayland display, no real home mounted, USB and audio devices absent, and networking disabled. The source was an empty genuine 14-system-list ITL; fixtures were generated locally (silent AAC, colored H.264 frames, invented test EPUB and empty-page PDF). The actual iTunes UI imported four differently tagged video fixtures, one M4B audiobook, and a PDF. The EPUB did not produce a record. Genuine ITL had six records, while the iTunes XML export had five (the PDF is retained only in binary ITL). SHA256 of every one of the original seven fixtures remained unchanged. Observed system lists exactly distinguished music video, movie, home video, TV and audiobook records; PDF Kind was `PDF document`. No assumptions about actual device playback follow from the observation.

Controlled second pass imported four more silent fixtures: season 1→7, episode order 1→13, dimensions 160×96→224×144, and an otherwise similar movie with silent AAC audio. The real iTunes UI exported nine rows; binary ITL retained all ten (including PDF). On reopening the earlier records, numeric Track IDs were reassigned by iTunes; Persistent IDs remain the durable identity key. For the exact 756-byte `mith` record in version 12.10.11.2:

- Full record offsets 272 and 268 changed uniquely with XML Season (1→7) and Episode Order (1→13) respectively. Both are read as LE u32; the vendor `Track` header excludes the 8-byte initial prefix, so its offsets are 264/260. Projection is gated to exact record length, version, and observed `MPEG-4 video file` Kind.
- Source video without audio had bit rate and sample rate zero and XML omitted both. Video with silent AAC audio had bit rate 2 and sample rate zero, and XML reported only bitrate. Existing already verified audio offset therefore suffices; zero video/PDF rates are omitted rather than inventing them.
- XML uses `Series`, `Episode`, `Season`, `Episode Order` and `Has Video`, not guessed `Show` or `Episode ID` names. Existing decoded ITL text field projections now use the XML names; fallback UI reading of earlier names remains available.
- No unique numeric width/height header offset was established in the initial pass. The later descriptor inspection below proves a narrow H.264 width/height read-only projection. XML remains authoritative for HD, DRM and unspecified codecs, and generalized native nonmusic creation/append remains blocked.
- Direct ITL cache key includes projection v3 so an existing v1 read-only cache cannot hide the new category metadata; prior cache files are not deleted.

Optional real-fixture verification: set `WAPITITUNE_MEDIA_ORACLE_ITL` and `WAPITITUNE_MEDIA_ORACLE_XML` to stable copies of the second synthetic oracle pair, then run `cargo test --offline --test media_categories genuine_itunes_nonmusic_oracle_if_supplied -- --nocapture`. It matches IDs, locations, names, Kind, category, Series, Episode, Season, Episode Order, bit/sample rates against the genuine XML, checks the binary-only PDF record, and proves input ITL bytes unchanged. The native fixture and XML are local lab artifacts rather than committed proprietary-format binaries; regular deterministic synthetic unit/integration tests do not require Wine.

## Experimental native nonmusic construction: fixture-only proof

A third genuine iTunes pass tested a fresh independent constructor, not a clone of the real ITL. The existing audio constructor produced a new metadata-only baseline with unique identities, then a **separate scratch-only** transformation synthesized the observed category-specific track and association structures and system list memberships for seven generated local references. The lab used an exact observed video descriptor only for the identical synthetic H.264 160×96 silent video fixture; it does not cover arbitrary H.264, other codecs, or protected media.

The first scratch candidate accidentally had an 81-byte video payload instead of 84; iTunes accepted and normalized it, but the independent width/height regression failed on the pre-open input. That repair case was retained separately and is not counted as a valid generated descriptor. For the corrected second candidate, the descriptor was explicitly serialized as 21 little-endian u32 words and verified to be exactly 84 bytes (108 total with header). Real iTunes 12.10.11.2 opened the corrected candidate, exported six XML tracks with correct names, media kinds, categories, dimensions and season/order, and re-saved seven binary tracks including the PDF. The independently read binary after iTunes retained all seven generated PIDs and local paths and the library PID; XML omits PDF. All eleven synthetic fixture SHA256 checks matched (the seven candidate tracks plus auxiliary fixtures). No source media was copied or changed; no physical device/audio/network was involved. This establishes a viable narrow format, **not** a production writer implementation or cross-version compatibility.

Observed system memberships (zero-based ordinals in the verified 14-list system order; ordinal 0 is the master and contains every record):

| Media | Additional system ordinals | Observed mith offset 80 LE u32 | Observed offset 628 mask |
|---|---|---|---|
| Music | 1, 2 | Existing audio format values | Existing audio values |
| Music video | 1, 2, 3 | 0x00060004 (video-only H.264) | 0x20 |
| Movie | 6, 7 | 0x00090004 (video-only H.264); 0x00090033 with AAC audio | 0x2 |
| TV show | 9, 10 | 0x000a0004 | 0x40 |
| Home video | 8 | 0x00000004 | 0x400 |
| Audiobook AAC M4B | 12 | 0x00020033 | 0x8 |
| PDF | none | 0x00000003 | 0x800000 |

The little-endian high word at offset 80 corresponds to the known fixture's media kind and the low word to its encoding. Do not extrapolate to arbitrary containers. Native album association for TV differs from standard audio: flag 4, season at offset 44 and series `mhoh` subtype 0x130; same show and season groups cases. Non-TV video/PDF without an album have separate empty association records in the observed native file (flag 2). Audiobook author association uses existing audio-shaped flags and subtype 0x12d. This is why simply appending all records to the first three music lists or coalescing blank albums/artists would be wrong.

The video descriptor is opaque `mhoh` subtype 0x24, 108 bytes total (84-byte payload). Controlled two dimensions prove LE height then width at payload 0/4. H.264 codec marker is `1cva`; word at payload 36 matches H.264 level (10/11) in observed fixtures, but other scalar words remain unknown. Projection now reads dimensions only when exact record version/length, unique descriptor length, codec marker and plausible bounds match. It does not synthesize a descriptor from guessed values. A future production spec should use an explicit MediaKind and validated codec descriptor/minimal format, independent of music `TrackSpec`; constructor and append must reject ambiguous/unsupported categories, update only the relevant master/system and association records, verify full re-projection, preserve all untouched native opaque records, and perform genuine reopen/export acceptance across format/size/tag variations before enabling writes.

The optional regression for the constructed proof accepts `WAPITITUNE_MEDIA_GENERATED_ITL`, `WAPITITUNE_MEDIA_ACCEPTED_ITL`, and `WAPITITUNE_MEDIA_ACCEPTED_XML`, uses only stable copied lab artifacts, compares all PIDs/paths/categories/system list membership and independent XML metadata, and checks both ITL files stayed byte-identical during the read. The scratch transformation is deliberately not shipped as a production API. No generalized new movies, TV, music videos or PDF native writer is enabled by this commit.

The corrected generated-candidate test and genuine controlled import test both ran with their actual copied laboratory fixture pairs: all four media integration tests passed (including guarded access and actual M4B scan).

## Integrated GUI verification

The actual integrated native Qt executable was tested in both private modes. Offscreen pure software Qt Quick returned exit 0 and all three explicit phase markers (movie decoder with valid frame dimensions and advancing position, M4B playback, guarded local PDF URI). Its screenshot was gray, so this was not counted as rendered video evidence. A second isolated virtual Wayland compositor using Mesa software OpenGL returned exit 0, all three phase markers, identical original fixture hashes, and a screenshot with 381,290 blue pixels in the video area; visual inspection confirmed the expected blue frame and usable pause/seek controls. No audio device, actual user display, network or USB was mounted; no external book reader launched. The strict wrapper now requires all phase markers plus clean exit, and additionally blue rendered pixels when `--virtual-wayland` is selected.

### Observed local audio properties

Get Info → File distinguishes the stored library record from an explicitly
requested, read-only inspection of the selected local audio file. The latter
reports detected container, codec (where available), sample rate, channel
count, bit depth when meaningful/reported, duration, size and audio bitrate.
It does not rewrite the catalogued fields or the source ITL: for example a new
native FLAC or ALAC record may omit bit depth/channel count while the file
inspection reports them separately. This is an on-demand metadata observation,
not a claim that iTunes serializes these values or that a device can play them.

Inspection refuses protected indications, remote/nonlocal URIs, links,
nonregular files, books and video categories; uses a regular read-only
descriptor, metadata-only bounded reads, and source/selected-record
revalidation. Unknown/unsupported values stay absent, with errors presented
instead of guesses. No tag parsing, cover decoding, transcoding or device I/O
is requested.

The actual integrated mixed-library Music/All/File tests passed using synthetic
fixtures: music-only selector, rows and album/artist facets, explicit mixed
A–book–A playlist, back/forward and category-specific columns; the same actual
source menu actions work when the local menu is hidden with Ctrl+M. Explicit
File tab click observed PCM 22.05kHz, two channels, 16 bits and duration without
changing the absent stored native channel field, ITL or media bytes. Protected
and remote references refused. The separate native AAC append test preserved
combined and dedicated views and independent native Music/Audiobooks lists.

### Mixed native-source compatibility review

The previously verified sixth checkpoint could write a new ITL from a
folder containing generated WAV + M4V + PDF + a text sidecar, reporting one
imported, three ignored and no warnings. That was a real synthetic CLI
reproduction, not a partial codec claim: the ordinary recursive audio scanner
filtered video/document suffixes before the strict native profile validator.
A managed/drop-folder expansion could similarly omit them.

The native paths now distinguish recognized **potential media** suffixes
that the audio scanner does not examine from ordinary other unscanned
files. Every such regular local media-like file blocks native initial
reference/managed import and reference/managed append before publishing an
ITL or copy; explicit dropped files and nested dropped folders share that
guard. The error lists the total and up to 100 exact URI/path examples.
An ordinary sidecar remains ignored, and an unreadable/invalid audio file
retains the established scanner warning behavior instead of newly blocking
all healthy audio. Warning and ignored counts, bounded warning examples
and omitted metadata fields are surfaced rather than claiming full import.
The original strict native M4B/MP4 profile guard remains in place.

The new explicit `preview-native-media SOURCE [SOURCE…]` command and
“Vérifier la compatibilité des sources…” action in the initial/native
append confirmation run the existing metadata scanner and native profile
classifier without an ITL destination, copy staging, selection rewrite or
automatic import. Reports show separately:

- regular files whose scanned properties fit the implemented native
  reference profile (not a guarantee of compatibility with a specific
  existing native graph, future source state, or physical device);
- recognized potential media not examined by the audio scanner (e.g.
  video/document/MP4 suffix; suffix is not proof of actual content/codec);
- examined media rejected by the strict native profile/field rules;
- scanner warnings including malformed audio, and other unscanned files.

Review examples are limited to 100 exact URIs and display paths per group;
counts reflect entries actually examined. Folder preview is bounded to one
million traversed entries and 100,000 audio candidates; smaller selections
are required if a limit is exceeded. No automatic extra full metadata scan
is added to ordinary import; explicit preview can itself take time. A
normal import revalidates the chosen files as before. Users may instead
manually choose the compatible files or a different folder. No subset is
automatically applied, and generalized native video/PDF writing remains
disabled. Ordinary local/legacy nonnative scanning retains its prior
behavior.

Synthetic regression includes initial reference/managed fill, native
reference/managed append, explicit mixed drop and recursive folders,
legacy scan, bounded path reports, a suffix-only M4B negative, cancellation,
and source/ITL/ownership byte preservation. The actual Qt smoke uses only
generated silence/color frames and a synthetic PDF signature.
