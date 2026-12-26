# Explicit physical FLAC text tags (restricted first implementation)

This is a separate operation from ordinary Get Info/catalogue metadata edits.
It does not update the catalogue, write to a device, fetch metadata or alter an
ITL. It is intentionally limited to ordinary local catalogue references to
native FLAC files, not references through a direct or imported historical ITL
or recognized organized-copy paths (`Ajouts-ITL`, `Ajouts`). Do not use it on
copies governed by another application's integrity ledger.

## Review then apply

Supply one JSON file describing only fields to set (not clear):

```json
{"Name":"New fictional title","Artist":"Fictional artist","Album":"Fictional album","Album Artist":"Fictional ensemble","Genre":"Rock","Track Number":3,"Year":2020}
```

From an independent local catalogue with an ordinary canonical FLAC source, use the separate explicit Get Info file-tag review (fields unchecked initially), or:

```sh
rockdock flac-file-tags-preview /absolute/library.sqlite 1 /absolute/fields.json -
rockdock flac-file-tags-apply /absolute/library.sqlite 1 /absolute/fields.json - EXACT_PREVIEW_TOKEN --replace-original
```

The final `-` in the preview requests an automatic, unique-by-original-hash
sibling backup path. Alternatively provide an explicit nonexisting sibling
backup and use precisely the same path in the apply call. Review shows the
exact source, backup, file SHA, catalogue/track identity, current and proposed
values, and audio-tail SHA. The apply command independently reconstructs the
review; any changed token, source, catalogue or occupied backup blocks the
operation. Close other tag editors for that track before applying.

The transaction requires a canonical, owned, writable, single-link ordinary
regular file without ACLs, xattrs or special bits, with an owned source
directory not writable by other users, and an atomic exchange-compatible
filesystem. The original bytes are saved in a verified private backup before
publishing a staged file. Uncertain concurrent replacement retains recovery
files rather than clobbering unknown entries. A late cancellation can leave
a verified backup even though it does not replace the source. A no-op creates
no backup.

A successful write changes the file only. Elisa/Picard can re-read the changed
tag when they next scan it; Wapititune's catalogue will still have its own
metadata until the user explicitly updates it. There is no automatic rename,
move, library metadata update, delete, synchronization or write to a device.

## Preservation and deliberate limits

- The original FLAC vendor string, exact unrelated comment entries (including
  repeated unrelated keys), all unrelated native metadata block payloads in
  order, and the complete audio frame tail must match. The staged file is
  independently re-read for requested values and audio properties.
- Only Name, Artist, Album, Album Artist, Genre, Track Number and Year are
  settable. Numerical track/year input is a positive integer (year 1000–9999);
  plain track values only. Existing complete dates, track/total pairs and
  duplicate or alias-conflicting selected fields are refused. Clearing fields
  and replacing multi-value fields are deferred.
- Exactly one existing valid VorbisComment block is required; malformed block
  structure, leading ID3, unsupported file formats, unsafe metadata, protected
  media or unsafe source/backup identities are refused.
- MP3 physical text metadata requires the separate strict ID3v2.3/v2.4 profile (see MP3_FILE_TEXT_TAGS.md); the GUI dispatches the same review by authoritative local path, not a guessed format.
  Existing MP3/FLAC artwork operation and export-to-new-copy tagging remain
  distinct. Do not claim broad ID3 editing or device compatibility.
- Verification is on fabricated silent FLAC samples and adversarial synthetic
  path/backup fixtures, not any family music or physical device.
