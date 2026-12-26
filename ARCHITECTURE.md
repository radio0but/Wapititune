# Architecture and compatibility roadmap

## Native Rust direction (production)

Marc-André has chosen Rust as the production implementation. Preserve the
existing Python/PyQt5 screens, tests and sample data as a UX and behavior
reference, not as the final runtime. Do not remove or rewrite them until
the replacement demonstrates equivalent behavior.

- Core: native Rust; the first XML adapter is working through libxml2's
  forward-only reader, with FFI confined to a narrow RAII module. Its current
  typed JSON representation is an intermediate migration implementation,
  not a claim of optimal memory use: it still materializes the whole plist.
  Reject malformed input, avoid unsafe entity substitution/DTD loading and
  use explicit path/device authorization boundaries.
- Indexed SQLite catalog milestone now implemented with raw metadata, stable source IDs, independent playlist ordering and bounded page queries; migrate absolute path mapping,
  binary plist and ITL adapters only where validated. For large libraries,
  import in bounded batches to a local SQLite catalog; keep canonical source
  identifiers and avoid cloning all metadata into each row.
- GUI candidate: GTK4 with gtk-rs, with native desktop controls,
  `ColumnView` and virtualized/recycled row factories; keep sorting/filtering
  in an indexed data model, not one widget per track. Show progress and
  cancellation for large imports; background I/O with bounded workers,
  never block the GTK main loop. The user-approved iTunes-inspired layout
  remains the interface reference. GTK4 development libraries are available locally; the optional gtk4-rs 0.10 dependency has now been downloaded and built in the project/Cargo cache only, without system package installation. A first functional native GUI uses ColumnView with bounded catalog and playlist pages, plus background import/preview workers. Qt 6 is also installed; benchmark the options
  if GTK4 fails desktop integration or accessibility requirements.
- Rendering: use ordinary native list/table controls and existing OS theme,
  rather than a browser engine. Keep custom art minimal and independent.
- Audio and USB: separate optional native adapters; no playback or device
  access without explicit selection.

### Performance acceptance gates

Establish benchmarks for synthetic 10k and 100k track catalogs (follow up
with 1M only when resources permit). Record cold and warm startup, import
wall time, peak RSS, search response time, scrolling/UI frame stability and
SQLite storage. Compare debug and optimized production builds on the same
machine and data, under controlled system load. User-facing claims must
cite measurements, not merely the use of Rust. Do not run heavyweight
benchmarks on the active WapitiCraft simulation machine without coordination.


## Boundaries

- **Source adapters:** convert exported iTunes XML/plist, and eventually
  supported ITL versions, into a common in-memory normalized library.
- **Library model:** preserve track and playlist identities, persistent IDs,
  original ordering, folders, ratings, play counts, dates and custom metadata.
  Later add a local transactional database with explicit provenance.
- **Media resolver:** logical paths, explicit mappings, later optional
  user-authorized verification. No implicit network or file copying.
- **Device adapters:** independently versioned compatibility for classic iPod
  and modern Apple-device families; no device write operation in this milestone.
- **UI:** later a straightforward desktop interface for importing, selecting
  playlists, previewing changes and synchronizing. Keep it decoupled from the
  migration engine. Rust adapters should be used for production, keeping migration behavior and source data fidelity.

## Candidate integrations (not vendored or used)

- [itl-rs](https://github.com/quinnjr/itl-rs): MIT-licensed experimental
  proprietary ITL database reader/writer; investigate supported versions,
  fidelity and corruption handling independently. No blanket compatibility
  with all legacy iTunes databases is promised.
- [libgpod](https://github.com/gtkpod/libgpod): candidate adapter for supported
  classic iPod generations; review upstream license/dependencies, USB
  compatibility and database variants before integration. Different iPod
  generations need separate verification.
- [Rustunes](https://github.com/fbiba/rustunes): MIT-licensed independent
  music synchronization implementation for a limited set of modern devices.
  Upstream reports narrow iPhone testing (two devices of one model / four OS
  versions); iPad support is not established. Playlist editing and device
  backups are not presently supported there. Local media, not cloud/DRM
  content, is the relevant use case.

Sources for XML export: [Apple iTunes user guide](https://support.apple.com/en-euro/guide/itunes/itns2998/windows).

## Milestone gates

1. Read-only import using synthetic fixtures (this release).
2. Obtain exact target iPod/iPad models, OS versions, legacy iTunes version.
   Design version-specific support matrix; obtain explicit approval before
   opening a copied real library. Keep original database unchanged.
3. Validate selected ITL adapter against synthetic fixtures and approved copies;
   compare library and playlist counts, ordering, identities, ratings, artwork.
4. Read-only device detection and inventory after consent. Plan sync with
   a dry-run diff, backup/restore strategy, safe file operations and persistent
   mappings. Never erase a device or replace its library by default.
5. First write tests only on explicitly authorized test media/device/library,
   with rollback and integrity checks before real-world adoption.
6. A native Linux-friendly GUI and distro packaging after the underlying
   data paths are verified.

Do not treat a passing plist importer as proof of ITL or USB compatibility.
Modern iPad/iOS support depends on actual model/OS and protocol constraints.

See [DEVICE_SYNC.md](DEVICE_SYNC.md) for the native device UX, actual compatibility evidence and bidirectional playlist release gates.

## Qt production decision (Marc-André)

Use native Qt6/CXX-Qt on KDE, rather than GTK4 for the final UI. The new
Qt Rust crate shares the core engine through a path dependency; QML is only
the native visual/interaction layer. Bounded 100-row views retain the SQLite
index; folder scans and catalog creation run in a cooperative background
worker. Real controls are tied to actual Rust operations; unavailable device
functions remain explicitly disabled rather than simulated as connected.
The previous GTK4 and Python implementations remain historical references
only and are not production UI targets.
