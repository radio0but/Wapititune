# Folder scan optimization (experimental)

Based on original RockDock commit 763a9f4d470c6760f14f76e63b7bde23a5476b71.

The scanner still visits directory entries in sorted traversal order, checks
symlinks, file identity, and source fingerprints, and reads all existing metadata.
The healthy-file Lofty path remains serial to avoid seeking across an HDD.
Only exceptional MP3 metadata recovery is queued (up to 32 candidates per
directory batch), and at most two FFprobe workers run concurrently by default.
Each recovery operates on the exact validated, open read-only descriptor. Results
are committed in original scan order. The fallback duration is still marked
unverified; no optional fallback is skipped for speed. Cancellation of an
in-flight FFprobe is checked every 10 ms and reaps the child. The caller retains
the same atomic catalog/copy transaction responsibilities.

For debugging/performance comparison, set `ROCKDOCK_SCAN_WORKERS=1` for fully
serial recovery, or up to 4 workers (limited by available CPU). No persistent
settings or schema changed. Known exact references still use fingerprints to
skip reading metadata, and recovery/rejection reporting is unchanged.

## Measurements

Synthetic experiment on the same physical drive, 600 freshly generated short
silent audio fixtures: 540 imported (including 30 recovered nonstandard MP3),
60 invalid files. All raw track metadata and track IDs matched baseline except
the expected Date Added timestamp; complete reports matched. CLI timing
includes scan and temporary catalog creation.

- Earlier exact baseline warm repeats: 4.192 and 4.214 s.
- Final implementation, after other compilation finished: baseline 3.968 s;
  two recovery workers 2.266 s; four 1.764 s. First final run overlapped a build
  and is excluded from this comparison. An earlier two-worker run was 2.386 s.
- Two workers reduce wall time by approximately 43% on this deliberately
  fallback-heavy workload; four are available for testing, not the default.
  This is **not** a claim that a cold real library scan is 43% faster.
- Bounded authorized HDD sample (105 files, no recovery, read-only) in earlier
  general parallel prototype: first serial baseline 4.079 s, warm baseline
  0.187 s, warm parallel 0.189/0.199 s; full metadata matched. The difference
  indicates caching and storage latency dominate healthy files. The final
  implementation therefore keeps normal reads serial. No global cache was
  flushed, and no real media or original catalog was altered.

Integration: `cargo test --release --offline --test folder`: 13 passed,
1 deliberately ignored benchmark. Coverage includes format recovery,
deterministic batches, fingerprints, warnings, cancellation and managed copy
transaction races. The scan remains usable by the existing CLI and Qt backend;
no live Qt app or persistent format migration was attempted.

## Healthy-file path: buffered seeks

Lofty repeatedly seeks within already-read headers and tag blocks. A plain
`BufReader::seek` discards the buffer, even for a one-byte rewind, and
`stream_position` can add an unnecessary underlying seek. The second change
introduces `MetadataReader`, a small seek-preserving adapter that tracks the
logical position and reuses the existing buffer via `seek_relative`. It still
uses the exact same Lofty format sniffing, tag and property parsing, art policy,
validated descriptor, and before/after fingerprint. The known file length used
for SeekFrom::End comes from that descriptor; concurrent changes are rejected
by the same final fstat check. No format shortcuts or metadata fields removed.

Controlled profile of 1,600 generated healthy silent MP3/FLAC fixtures (warm
cache, same inputs and parser, repeated alternated):

| Stage | old | new |
|---|---:|---:|
| Walk/sort | 4.19 ms | shared |
| Path/stat/canonicalize | 10.69–10.99 ms | 10.77–11.52 ms |
| Open/fstat | 3.36–3.40 ms | 3.38–3.61 ms |
| Probe, tags and properties | 22.86–23.20 ms | 9.20–10.07 ms |
| Final fstat | 0.98–0.99 ms | 0.97–1.02 ms |
| Underlying reads | 13,600 | 3,200 |
| Underlying seeks | 27,200 | 4,800 |
| Bytes passed through underlying reads | 91,888,000 | 19,765,600 |

About 58% less **warm parser time** and 76.5% fewer reads / 82.4% fewer seeks.
OS calls and bytes are not physical disk head seeks or measured physical disk
bytes. End-to-end CLI times fluctuated (old 0.399/0.660 seconds, new
0.167/0.381 seconds; first old 1.093 seconds not comparable). A second
controlled experiment evicted only the generated files' page caches with
POSIX_FADV_DONTNEED between scans: 120 files, old 0.649/0.337 seconds, new
0.447/0.518 seconds. That small cold-ish sample is inconclusive; directory and
drive caches and other disk workloads remain uncontrolled. No full real
library scan was run and no iTunes comparison was attempted.

Full raw track metadata matched the prior implementation for all 1,600 healthy
tracks and separate synthetic tagged AIFF, FLAC, M4A/AAC, MP3, Vorbis, Opus,
WAV and WavPack examples. The new reader also has cursor-equivalence tests
(including negative, tail, and beyond-EOF seeks) and a read/seek counter test.
The folder suite again passes all 13 active tests. To rerun microprofiling on
the generated fixture only:
`ROCKDOCK_SYNTHETIC_SCAN_FIXTURE="$PWD/bench/healthy" cargo test --release --offline --lib profile_healthy_synthetic_fixture -- --ignored --nocapture`.
