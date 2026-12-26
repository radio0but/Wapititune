# Native music-only ITL guard for other MP4 media

**Later narrow exception:** [verified AAC-LC audiobook profile](NATIVE_AAC_AUDIOBOOK_PROFILE.md) enables only that exact, explicit M4B shape. The original guard evidence below remains the behavior for all unsupported inputs.

The production file-scanning paths previously mapped AAC/ALAC in a .m4b
container to an ordinary music TrackSpec. This is incorrect for audiobooks.
The genuine version-scoped laboratory proof shows an explicit MP4 `stik=2`
changes native mith media kind; the suffix alone is not sufficient. Native
audiobook-specific record construction remains restricted to independent
fixtures, not generalized production creation. See MEDIA_COMPATIBILITY.md.

The existing Lofty MP4 scan reads the typed ilst atom before converting to
generic tags, from the same opened/fingerprint-checked descriptor, with no
additional read or decoder. The internal row stores the explicit integer,
the distinction "absent", or "invalid" for unexpected/duplicate/multiple
values. Metadata-only folder scan still recognizes these files and existing
library media projection/playback behavior is unchanged. The shared native
music-only TrackSpec conversion now refuses all .m4b input, as well as MP4
with any media kind other than absent or a single integer 1 (ordinary
music). The entire unsupported native batch is refused with a useful
message, rather than silently insert an audiobook into Music. No unsafe
partial book import is performed. The existing scanner does not accept
arbitrary .mp4 video extensions. An absent media-kind atom is not evidence
that arbitrary future video containers are audio-only.

Native ordinary AAC M4A (explicit music=1 and absent kind) and ALAC M4A
(absent kind) remain supported. Synthetic tests exercise suffix-only M4B,
explicit book 2, video 9, unknown 127 and ambiguous 1+2 in M4A containers,
all still readable as catalog metadata. Native initial reference/managed
fill, reference append and managed copy append all refuse unsupported
inputs before editing or copying, preserve existing ITL/owner artifacts and
source bytes, and never create the managed destination. Normal local
AAC initial fill and ALAC construction succeed. ALAC test generates silence
via FFmpeg if installed (optional on other hosts). Entire constructor
integration suite: 19 passing, zero failures on the test host.

The manual experimental metadata-only LibrarySpec/NativeEdit::AppendTracks
caller API still does not inspect actual files by design: these caller
supplied records are not authoritative file-classification evidence or the
production import path. This guard does not claim actual file kind
validation there. No generalized native audiobook, video, PDF format or
physical device writes have been enabled.
