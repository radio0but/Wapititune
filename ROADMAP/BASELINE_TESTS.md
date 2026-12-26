# Development test baseline — 2026-12-26

This is a private test candidate, not a stable release. The test evidence below applies to the source in this reviewed baseline
snapshot; it was collected before the documentation-only summary. No installation or
actual hardware synchronization was performed. All runtime test media in
this baseline are fabricated silent/video fixtures unless explicitly
identified in the historical ITL roadmap.

- Rust core: 136 tests passed, zero failures, six ignored.
- Actual native Qt: localized fresh Music/Wapititune first launch, initial
  folder fill, exact ownership-marker hash/mode, original synthetic media
  unchanged. Ordinary native ITL list create/append/reorder exact repeated
  occurrences/remove/rename/delete, supported metadata, native local
  recommendation playlist, source bytes preserved.
- Native reference append: actual folder/menu/drop workflow, explicit
  reference switch when copy-organized preference selected, duplicate no-op
  and two exact previous-ITL backups, unchanged synthetic media hashes.
  Native organized-copy append deliberately unavailable.
- Progressive import: actual isolated Qt first synthetic row ~112 ms,
  immediate album/artwork and explicit muted playback ~192 ms; a successful
  exceptional-fixture scan completed ~4.196 s. Cancel left target directory
  empty; success produced marker mode 0600 with SHA matching ITL. Prior
  catalog byte-identical. Timings are synthetic, not a real cold-disk claim.
- Apple: actual isolated Qt copied synthetic Music playlist A–B–A saved into
  an owned independent ITL with previous revision backup and unrelated
  playlist/source snapshots unchanged. No real device, pairing, USB writes
  or native iPod/iPad Music synchronization tested.
- Mixed media: actual isolated virtual Wayland visible synthetic video
  decoded/rendered with advancing position, audiobook playback, guarded
  local PDF reference; all source hashes unchanged. No protected media
  access and no native non-music ITL writer certification.
- Android/Musicolet: actual offscreen Qt playlist/item inclusion and
  exclusion, preview worker cancellation, modal cancel/confirm; selected
  A+C copied byte-exact into owned local test folder and M3U8 A+A preserved,
  B absent, unrelated sentinel unchanged. No physical Android, USB-MTP or
  player acceptance tested.
- CD import: actual offscreen Qt synthetic TOC mock only (no physical
  device inspection), track/metadata/FLAC selection, dry-run, confirmation
  cancellation and actual worker cancellation; real synthetic PCM-to-FLAC
  encoding and final tags/one-track publication verified. No other files
  written, source media/catalog hashes unchanged. Physical drive unverified.
- KDE/Wayland: isolated virtual compositor app-id and icon protocol plus
  KWin shadow create, maximize unset, restore create. Actual 900×600
  compact window capture shows close control and full footer, four corners
  alpha zero. Automated geometry test still reports code 227 because Qt
  coordinate mapping disagrees with visible captured placement. This is
  not an automated geometry pass; physical desktop acceptance remains.
- Warm owned 40k synthetic ITL A/B actual first Qt frame median 4.411→1.127s
  on an identical hash/index; after samples variable. Fresh catalog album
  facet warm 40k Rust benchmark 107.503→11.617ms, index build overhead
  ~27.8ms. No real cold-disk or hardware performance guarantee.

The family protocol remains: retain original ITL, linked media and VM;
open a copy first, compare metadata/paths/PIDs, and do not enable native
writes to an arbitrary Apple library. Physical Apple hardware work requires
separate owner consent and successful read-only verification. The private
bundle requires runtime preflight and target Qt compatibility; no public
binaries or release tag.
