# Verified native transaction projection reuse

Source comparison: previous frozen managed-copy checkpoint and isolated
projection-reuse implementation. Exactly two duplicate projection imports of the
same immutable buffers have been removed. The source projection is parsed
once from the exact bytes held under the pinned-parent edit lock; the output
projection is freshly parsed once from the completed candidate, independently
validated against expected tracks and playlist occurrences, and returned with
those verified bytes. Both full native graph parses, independent projection
comparison, schema1/2 marker and copy-ledger validation, parent/inode/file
ownership and exact byte checks, hash-bound transaction guards, exclusive
stage/backup, exchange, revalidation, and rollback remain in place. None of
those independent checks are replaced with an inferred graph or metadata-only
promise.

## Reproducible metadata-only benchmark

`tests/bench_native_projection.py BASELINE_CLI CANDIDATE_CLI CONSTRUCTOR_PROBE`
uses a new synthetic spec with 40,000 tracks (no corresponding media files),
constructs an independent native ITL, adopts an owned copy, and clones
identical bytes and ownership marker for each run. Do not use a user library.
Perform in a fresh private tmpfs/no-network/no-device sandbox with matching
release compiler configuration; run one process at a time. Alternate the
baseline and candidate order for three fresh create trials. One optional
preliminary debug pair can be obtained with BENCH_TRIALS=1 and
BENCH_CREATE_ONLY=1. The script checks transaction backup SHA, owner marker
SHA and permissions, old A-B-A duplicates and exact new list ordering, 40k
persistent track identities and metadata edits; it compares source and
base SHA after the run. It is a CLI transaction benchmark, not a physical
HDD scan, actual Apple library test, or Qt rendering benchmark.

Release binaries (optimized, same generic x86-64/lld, profile release thin LTO,
one codegen unit, stripped symbols, remapped source paths):

- Baseline e1e18d3e0879be0d34d2b75c94a761da1409c2a7ba6950b941ef2dd369bec794
- Candidate dc6bf3bb118c0f6659c910d8c86f3e3e67c4dca3359da6b1b592ea1e480ca7ad
- Shared exact input ITL SHA 0f52ca337ff15c9771cb47c8862501a9e1697a6cf896013a34a3cf82f32cd897 (4,534,895 bytes).

### Measured wall time, seconds (synthetic, one machine)

| operation | baseline | candidate |
| --- | ---: | ---: |
| Create 25-occurrence ordinary playlist, trial 1 | 3.054 | 2.266 |
| Create, trial 2 | 3.039 | 2.247 |
| Create, trial 3 | 3.115 | 2.268 |
| Create, median | **3.054** | **2.266** |
| Rename | 3.030 | 2.217 |
| Reorder | 3.037 | 2.208 |
| Single rating | 3.059 | 2.230 |
| Artist/album association rebuild | 3.066 | 2.254 |
| Derived index rebuild, after final edit | 1.015 | 1.014 |
| Warm reopen | 0.007 | 0.008 |

Median create transaction latency is **25.8% lower** (0.788 s saved). Other
single-run edits are consistent with this effect, but are not medians. CPU
time is close to wall time, as expected on this metadata-only tmpfs fixture.
Derived index performance is unchanged. Do not infer the same speed on
physical storage or an Apple-authored library.

Preliminary same-profile debug pair: 17.851 s → 13.845 s create; derived
index 3.726 s → 3.681 s. This is a single controlled pair, not a release
performance claim. Full core regression `cargo test --offline -j1` passed
on the isolated candidate, including the existing schema2 managed copy
ledger, cancellation, stale owner, tampered published batch, stage/path
symlink, native folder hierarchy, duplicate occurrence, and rollback tests.
The 40k benchmark itself uses schema1 and fictional metadata, not physical
copying or a schema2 performance claim. No real library, media, Qt build,
installation, network request or frozen package change occurred.
