# Native ITL: reviewed one-step library undo (development)

Scope: ordinary native playlist create/rename/member change/reorder/delete and
native track metadata edits, recorded by this version of Wapititune only.
No history guessing based on backups, dates or names. No media additions,
first-fill, managed copies, physical tags/artwork, device writes or sync is
undone. This does not restore a historical Apple ITL, migrate a library or
provide an automatic undo/redo chain.

After a verified committed native edit, the exact current ITL/owner and
displaced previous ITL/owner hashes, device/inode identities, parent identity,
library PID, same schema2 ledger digest, exact same-transaction backup names,
and action summary are recorded in a private versioned receipt. A private
Linux user xattr on the exact newly installed owner-marker file binds the
receipt SHA-256 without altering schema1/2 marker JSON bytes. It is created
exclusively, not overwritten. If supported xattrs or receipt durability are
unavailable, the ordinary edit remains saved with a warning that undo is
unavailable. A marker copy, migration to another filesystem, previous
version without receipt, stale/corrupt receipt, changed backup or missing
ledger does not confer an undo grant. Same-UID malicious alteration of all
authority files is not a security boundary.

Preview validates exact receipt/owner binding and independently unwraps,
parses and validates both native ITLs, their exact identity/paths/kind/size,
library and marker data and immutable managed-copy proof. This is read-only;
no media file opened. Confirmation uses a token bound to this reviewed
receipt and current revision. Under the ordinary native edit lock and pinned
local directory, the previous exact bytes are staged as new independent
files; native ITL and owner marker are exchanged only with the exact known
current files. The current displaced revision survives as two new recovery
backups. The original previous backups and ledger are retained.

Cancel or changed state before publication stops the action. If exact
transaction exchanges can safely be reversed, rollback restores the old
current ITL and owner; otherwise preserve recovery files and refuse further
undo. After verified commit the operation is complete, not cancellable.
The restored ITL/owner have new inodes and no receipt grant. There is no
implicit repeated undo, redo command, physical file deletion or alteration.

Core APIs: preview_native_undo and apply_reviewed_native_undo; both require
exact current SHA and local owned source path. UI must display action and
previous/current revision, explain library-only scope, require affirmative
confirmation and refresh disposable derived ITL index after commit.
