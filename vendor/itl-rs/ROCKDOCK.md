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
adapter. The upstream serialization API remains unused by RockDock; the
adapter only reads copied ITL inputs. No claim of binary ITL generation or
round-trip fidelity. Upstream format research was primarily based on iTunes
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
