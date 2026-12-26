# Vendored upstream ITL parser

Upstream: https://github.com/quinnjr/itl-rs
Version: 1.2.0
Pinned commit: 4164128b4f30e545ad63eeb93fb1270821174e26
Copyright (c) 2026 Joseph R. Quinn. MIT license retained in LICENSE.
Only source code and crate manifest copied; no upstream music, library
fixtures, examples or recordings included.

RockDock patch: bound compressed input externally in the adapter, and bound
the parser's decompressed output to 512 MiB, use bounded initial allocation,
reject a mismatching 144-byte envelope length/declared total file size in the
adapter. The production adapter only reads copied ITL inputs. An isolated Rust
example probes serialization; no production write or general round-trip
fidelity claim. Upstream format research was primarily based on iTunes
12.13; RockDock's actual validation must identify the tested exact version.

Further hardening: cursor bounds use remaining lengths; strict containing
section/item/metadata bounds, record counts and playlist count consistency
reject malformed/truncated records instead of silently accepting partial data.
Unknown metadata subtypes are retained as bounded opaque data, and smart
playlist criteria/info (0x65/0x66) classified as binary. This distinction was
confirmed against the genuine synthetic empty iTunes 12.10.11.2 library:
0x205 and 0x66 binary fields would otherwise be misinterpreted as text with
impossible string lengths. No relaxation of actual field size bounds.
Short playlist track references now fail rather than inventing ID 0.

The three upstream synthetic tests that formerly *expected* permissive
truncated data now assert rejection: truncated raw metadata and short
playlist track references (2 assertions/tests). All other vendor unit tests
remain unchanged; these modifications test the intended fail-closed policy.

Experimental compatibility patch: a version-gated 12.10.11.2 append path
validates the observed 3500-byte miph header and 84-byte mtph occurrences,
requires globally unique identities and unchanged metadata, updates exact
record length/count, and is used solely by the copy-only lab example. The
original generic mutation remains unvalidated. Genuine iTunes accepted the
corrected copy and independently re-exported the appended membership; see
../../ROADMAP/ITL_MASTER.md for the precise evidence and limitations.

Version-specific folder recognition: a private synthetic iTunes 12.10.11.2
oracle created a folder and exported its XML, then moved ordinary lists into
it. The exact 3500-byte `miph` record set byte 522 (raw-header byte 514),
while byte 465 (raw-header byte 457), the upstream 12.13 marker, remained
clear. SmartInfo (112 bytes) and SLst criteria (at least 136 bytes) confirmed
the folder descriptor. New `is_folder_v1210` requires the exact observed
record size and descriptor and is called only by the existing exact
12.10.11.2 envelope gate. Generic detection and older short-header fallback
remain unchanged. The direct-derived index key was versioned to rebuild
previously misclassified cached folder rows without touching source ITL.
No physical library or copyrighted music was used.
The genuine empty-folder, one-child and two-child copied-ITL comparisons each
returned zero hierarchy mismatch, invalid parent, playlist membership order
mismatch or PID mismatch and `playlist_identity_order_candidate=true`.
The XML intentionally omits the folder's native SmartInfo/SLst descriptor, so
the existing raw smart-rule report counts one difference for that folder;
this does not mean ordinary smart rules have been validated. Direct cache
key v4 is used for folder classification (v3 was already used for media).
