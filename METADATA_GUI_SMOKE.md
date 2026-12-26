# Metadata Qt smoke (source-only, pending integrated run)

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
- Source syntax check only at this stage: Python AST and QML lint (no syntax
  errors) completed. Native Rust/Qt bridge compilation and runtime smoke are
  pending the consolidated build; no claimed executed GUI success.
