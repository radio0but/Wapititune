# Explicit physical MP3 text tags (strict first profile)

A separate explicit Get Info physical-file review and CLI operation, not ordinary Get Info save. No device I/O, no
automatic catalogue change or physical text writing through direct/imported
historical/owned ITL or recognized managed-copy paths. Requires a canonical
ordinary local owned single-link file and safe parent, and the verified
sibling-backup and atomic-exchange transaction shared with artwork and FLAC.

The seven opt-in fields are **Name, Artist, Album, Album Artist, Genre, Track
Number, Year**. Supply a JSON object with only the fields to set. Numeric
fields are positive integers; year 1000–9999. Clear and multi-value editing
are not supported.

```json
{"Name":"Fictional title","Artist":"Fictional artist","Track Number":3,"Year":2020}
```

```sh
rockdock mp3-file-tags-preview /absolute/library.sqlite 1 /absolute/fields.json -
rockdock mp3-file-tags-apply /absolute/library.sqlite 1 /absolute/fields.json - EXACT_PREVIEW_TOKEN --replace-original
```

The preview shows the actual old/proposed file values, original and backup
paths, file SHA, catalogue identity and complete audio/container-tail SHA.
The application reconstructs the exact preview with the same patch and
backup path before writing. Existing backups, stale review, unsafe path or
unexpected concurrent changes refuse the operation. The file replacement is
verified and an exact original backup is retained; late cancellation may
leave a verified backup even though the source was not replaced. The local
catalogue and other applications' files are not modified.

## Accepted and refused profiles

- An existing plain ID3v2.3 or ID3v2.4 tag is required, with zero header
  flags, zero frame flags, correct version-specific sizes and zero padding.
  Unsynchronization, extended header/footer, malformed, compressed or
  otherwise specially flagged tags and other ID3 versions are refused.
- Selected frames are standard TIT2, TPE1, TALB, TPE2, TCON, TRCK, plus
  TYER (2.3) or TDRC (2.4). Existing scalar encoding must be valid Latin-1 or
  UTF-16 with BOM (2.3/2.4), or UTF-8 or UTF-16BE (2.4). New changed 2.3
  values are UTF-16LE with BOM; 2.4 values UTF-8. A semantically unchanged
  selected frame retains its raw encoding and bytes.
- Duplicate selected frames, NUL-separated multi-values, ambiguous
  artist/genre separators (including names such as AC/DC), numeric/compound
  genres, track+total pairs, complete recording dates and conflicting date
  frames are refused. A custom TXXX description matching a selected standard
  field is also refused. The independent reader must agree with both the
  original selected scalar and the staged replacement.
- ID3v1, APEv2, Lyrics3 and trailing secondary ID3 tags are rejected to avoid
  conflicting legacy metadata. Untouched frame headers and payloads, order,
  original padding bytes and the entire remainder of an accepted MP3 are
  preserved exactly, including APIC, private and unrelated custom frames.
- Other MP3 profiles may still be read or exported in a new copy; do not
  broaden this physical original-file operation or claim compatibility with
  a family collection before inspecting actual file profiles. No automatic
  renaming, organization, catalogue metadata update or device sync.

Synthetic-only verification uses the project's generated silent MP3 fixture,
plain 2.3/2.4 constructed headers and fabricated metadata. No real music,
physical device or user media is used.
