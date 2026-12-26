# Read-only legacy artwork cache: verified narrow profile

Verified using genuine iTunes for Windows 12.10.11.2 in a private offline Wine
namespace, no physical display/audio/USB, no real user collection, no Apple
Store account/network. Four generated silent MP3s each had a generated JPEG
cover (red, green, blue, and an asymmetric test pattern). iTunes created four
local .itc2 files and exported four exact track persistent IDs with one library
persistent ID. The raw pixels from the asymmetric 320×320 variant matched the
source JPEG's decoded RGB bytes exactly, including orientation.

The verified filename path relative to the selected ITL's directory:
`Album Artwork/Cache/{LIBRARY_PID}/{T&15:02d}/{(T>>4)&15:02d}/{(T>>8)&15:02d}/{LIBRARY_PID}-{TRACK_PID}.itc2`;
IDs are uppercase 16-digit hex; shard components are zero-padded decimal.
The observed header has big-endian length 284, magic itch, fields 2/2/2/0, artw.
The three item records (128×128, 256×256, 320×320) have a 196-byte header,
exact lengths 65732 / 262340 / 409796, the library and track IDs at offsets
28 and 36, locl and bGRA markers, width/height at 56/60, canvas at 76/80.
The last 320×320 payload is tightly packed little-endian BGRA, opaque,
top-to-bottom (the canvas metadata is 400×400, not actual pixel dimensions).

The app fallback accepts only the private direct ITL index type, rechecks
the selected source file's supported header/library PID/length, traverses
only the exact seven pinned no-follow path components, checks stable file
identity and an 8 MiB bound, and validates every cache record's header IDs,
format, dimensions, byte length, and opacity. The selected largest image is
encoded to PNG locally. There is no enumeration, fuzzy name matching, remote
request, cache write, or source-file write. Embedded/local sidecar art and
explicit overrides retain precedence, including explicit hide. Cache fallback
can display the correct named track cover even if the mapped media is absent.

Actual cache-only recovery test: copy the exact ITL and four cache files into
a separate lab folder, map to separate silent MP3 copies stripped of covers
via FFmpeg; no sidecar images. Catalog retrieves four correct 320×320 PNGs,
including exact red, green, blue and asymmetric orientation samples. Four
original cache hashes and nine cloned cache/media/ITL hashes unchanged.
Malformed lengths, wrong PID, unknown type, opacity and extreme dimensions
are rejected by unit tests. Actual runtime GUI rendering still needs proof
on integrated binary. No legacy .itc, Download / Store / Custom / Generated,
album-ID inference, alternative image layouts or older iTunes compatibility
claimed. The main family workflow should first preserve the original iTunes
folder, including Album Artwork, alongside the ITL and media.

Optional oracle regressions are deliberately not bundled with generated/proprietary
application data. Supply `WAPITITUNE_LEGACY_CACHE_FIXTURE` (exact red .itc2) and
`WAPITITUNE_CACHE_ONLY_LAB` (exact synthetic clone with bare/ media) when running
`cargo test --lib legacy_cache_artwork`. Without those paths the synthetic
decoder regression still runs normally.

Actual integrated d1cf572 native Qt rendering verified: the initial generic
caption timer did not complete with a mixed source containing three blank
albums. The revised optional harness opens the same genuine ITL with mapped
bare silent files in an isolated virtual Xwayland window, resizes to 1450×920,
clicks the actual Albums item and verifies all four recovered covers through
rendered RGB pixels. Red/green/blue each occupied 34,596 pixels; cyan
8,281 and yellow 16,926 within the asymmetric cover. The unrelated blank
albums remained blank. The actual application was closed via its titlebar
and returned exit 0; nine source file hashes were unchanged. This is actual
rendering and read-only behavior, not hardware/Apple device validation.
