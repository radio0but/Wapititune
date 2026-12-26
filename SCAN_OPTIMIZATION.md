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
