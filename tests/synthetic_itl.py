# SPDX-License-Identifier: AGPL-3.0-only
"""Generate unencrypted fictional ITL-format fixtures for parser tests only.
Not a production ITL writer or proof of an iTunes-generated populated library.
Structure follows the attributed MIT itl-rs upstream format tests.
"""
import struct
import zlib


def u32(n):
    return struct.pack("<I", n)


def mhoh(kind, text):
    raw = text.encode("utf-8")
    return b"mhoh" + u32(24) + u32(40 + len(raw)) + u32(kind) + bytes(8) + u32(3) + u32(len(raw)) + bytes(8) + raw


def master(tag, count):
    return tag + u32(92) + u32(count) + bytes(80)


def msdh(subtype, body):
    return b"msdh" + u32(96) + u32(96 + len(body)) + u32(subtype) + bytes(80) + body


def make_fixture(tracks, members):
    body = bytearray(master(b"mlth", len(tracks)))
    for i, title, artist, album, path in tracks:
        fields = mhoh(2, title) + mhoh(3, album) + mhoh(4, artist) + mhoh(5, "Rock") + mhoh(0xB, path)
        extra = bytearray(184)
        struct.pack_into("<I", extra, 0, i)
        struct.pack_into("<I", extra, 24, 3000)
        struct.pack_into("<I", extra, 60, 2)
        extra[92] = 80
        struct.pack_into("<Q", extra, 112, 0xA000000000000000 + i)
        body += b"mith" + u32(200) + u32(200 + len(fields)) + u32(5) + extra + fields
    playlist = bytearray(master(b"mlph", 1))
    header = bytearray(536)
    struct.pack_into("<Q", header, 432, 0xB000000000000001)
    playlist += b"miph" + u32(544) + header + mhoh(0x64, "Fictional playlist")
    for i in members:
        playlist += b"mtph" + u32(36) + bytes(16) + u32(i) + bytes(8)
    payload = zlib.compress(msdh(1, body) + msdh(2, playlist), level=1)
    header = bytearray(144)
    header[:4] = b"hdfm"
    struct.pack_into(">II", header, 4, 144, 144 + len(payload))
    version = b"12.10.11.2"
    header[16] = len(version)
    header[17:17 + len(version)] = version
    struct.pack_into(">I", header, 48, 2)
    struct.pack_into(">Q", header, 52, 0xF000000000000001)
    # max_crypt_size stays zero; this is a synthetic unencrypted fixture.
    return bytes(header) + payload
