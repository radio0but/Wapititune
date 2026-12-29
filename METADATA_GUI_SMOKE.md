# Metadata Qt smoke (integrated synthetic verification)

- `python qt-desktop/tests/device_folder_cd.py cd`: existing guarded silent
  optical fixture now verifies computed 28-character Disc ID, cancel before
  lookup, explicit confirmation, two fictional response editions, no selection
  or field changes until separate confirmation, cancellation of edition
  selection, chosen edition applied while genre and track checkboxes remain
  unchanged, then the existing synthetic no-clobber FLAC extraction path.
- `python qt-desktop/tests/native_recommendation_mock.py`: creates three silent
  WAV files and a separate owned native ITL, seeds an existing A-B-A playlist,
  uses the actual Qt MBID association confirmation controls for three fake
  recording UUIDs, cancels the online confirmation once, then explicitly
  confirms the known seed. Mock response uses the real strict parser and
  ranking path, and saves the exact reviewed A-C-B order through the normal
  native edit path. Verifies final SHA ownership marker, 0600 private registry,
  old duplicate playlist, persistent track IDs, and unchanged media hashes.
- Both use the existing marked canonical temporary fixture and offscreen mode;
  native mock additionally checks exact source path, isolated cache, all three
  expected paths, and refuses to fall through to actual network on a bad guard.
  No arbitrary mock URL or external connection. Run in bwrap without network,
  audio hardware or physical display, as previous native smokes.
- Fix a real approval race: the recommendations dialog used to cancel a
  newly started native playlist save when it closed after the positive action.
  A commit flag prevents that close from cancelling the approved operation;
  ordinary dismissal still cancels pending preview work.
- Native Rust/Qt bridge compiled and both actual isolated Qt smokes passed.
  This verifies synthetic mock providers and local transactions only; live
  provider availability and physical discs remain untested.

## Metadata and artwork workflow (Dec 28)

- The Get Info dialog uses a bounded, scrollable content region and fixed aligned footer. The artwork tab has a large preview, local file picker or local image drop, and an options menu. Advanced physical-file operations remain separate in File and retain all existing review/backup/format gates.
- An explicitly owned editable native ITL can now store a local PNG/JPEG artwork override in a private, content-addressed artwork registry. This is independent of the disposable index and survives native text revisions, without editing the ITL or original audio. Track identity binds the canonical source path/library PID/track PID/mapped path. A historical/read-only ITL cannot create or change an override. This is WapitiTune-local artwork; it does not assert iTunes/iPod transfer of the artwork. Physical embedding remains separately reviewed.
- Details offers a MusicBrainz query for one selected track. The user checks or edits exactly title, artist and optional album before requesting data. Candidate releases retain distinct IDs, date, country, format and known track/disc positions, and only selected nonmissing fields are proposed. The selected edition fills the normal metadata draft, which is not saved until OK. No audio is sent; no provider is automatically chosen. Batch field editing already exists; an entire album's automated track matching and online cover download are not part of this change. CD exact Disc ID selection uses the existing CD workflow documented separately.
- Playlist artwork requests now use the same bounded replaceable priority mechanism as album views, but with track-level keys and visible rows first, then twice the viewport in the scrolling direction and once behind. A refresh after each completed batch retries previously deferred visible artwork. The album grid and grouped album keys remain distinct from per-track covers.
- `qt-desktop/tests/metadata_workflow.py`: actual Qt isolated silent fixture, owned ITL artwork persisted across native text revision, read-only refusal, remove/restore, compact and full-size footer, two fictional MusicBrainz editions, explicit selection and draft/OK sequencing, audio bytes intact. `qt-desktop/tests/playlist_artwork_prefetch.py`: 220 configured covers, rapid jumps, return to beginning, zero playback, cache bound. No real user's files, optical drive, iPod or online source used.

- The Artwork tab now offers **Save in audio file…**, using the exact displayed/previously configured cover. The reviewed staging copy is private, temporary, and removed when cancelled or after the operation. MP3 and FLAC supported by the existing guarded writer; physical changes remain explicit, with exact sibling backup and no audio re-encoding. The existing managed-copy/historical/protected-format safety gates remain. `scripts/test-file-artwork-gui.py --current` verifies an already configured cover is embedded, an independent reader extracts the exact bytes, backup is exact, PCM and catalogue unchanged.
