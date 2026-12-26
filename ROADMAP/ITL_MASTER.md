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

No production binary ITL writer or independent ITL creation tool is exposed.
