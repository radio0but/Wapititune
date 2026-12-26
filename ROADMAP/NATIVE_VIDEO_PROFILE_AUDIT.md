# Native H.264 + AAC movie-reference audit (iTunes 12.10.11.2)

Status: **research only; no production movie constructor or append enabled**.
Existing native ITL movie references and the Qt local playback path remain
available. The verified native AAC audiobook subset is separate.

## Independent controlled genuine oracle

The actual iTunes Legacy 12.10.11.2 UI imported eight generated, unprotected
MP4 envelopes with `.m4v`, explicit `stik=9`, H.264 `avc1`, and AAC-LC silence.
Visual input was a flat blue frame or generated animated test pattern, never
copyrighted media. The disposable synthetic Wine prefix and virtual compositor
were isolated from real home, network, audio and USB. Every input SHA-256
remained exact after import and export. Two failed setup attempts (invalid
synthetic filename path; stale isolated compositor socket) imported nothing
and are not proof cases. The successful run exported 17 visible XML tracks
(including nine previous synthetic references) and had all eight new films
in the binary ITL; the previous binary-only PDF also remained separate.

Every new movie had an exact 756-byte `mith` header with category/codec word
offset 80 = `0x00090033` and mask offset 628 = `0x2`. Every new movie was
present in system ordinals 0 (master), 6 and 7 only. None was in Music,
Downloaded Music, TV, Podcasts, Audiobooks or generic home-video lists.
The actual XML reported Has Video/Movie, MPEG-4 video file, the exact local
reference, duration/size, dimensions, and audio bitrate if nonzero. It did
not report Sample Rate for these movies, even when AAC was present. Do not
fill that native field from the audio track merely because FFmpeg can read it.

The exact reference movie record children were Name (2), Kind (6), video
descriptor (0x24), original path (0xd), and local URI (0xb). No arbitrary
actor/director/album/group data was tested here. Blank movie associations,
archive IDs/PIDs and membership must remain separate from music and books.

## Exact controlled measurements

LE words within the 84-byte payload of the unique 108-byte `mhoh` subtype
0x24, not absolute `mith` offsets, are shown below. Base descriptor words:

    96, 160, 1, avc1, 0, 1, 1, 0, 100, 10, 0xffffffff,
    10000, 24, 256, 10000, 0, 0, 0, 0, 0, 0

The on-disk codec bytes are `1cva` as observed previously; the numeric
fourcc represents avc1. The table omits record IDs, PID, date and size
changes that are ordinary per-file identity fields.

| Synthetic variant | Controlled source change | Descriptor payload differences from base | Track header differences |
|---|---|---|---|
| base | 160×96, 10 fps, 1 s, H.264 High profile level 10, AAC-LC stereo 44.1 kHz silence, SAR 1:1, flat color | baseline above | 148=405; 368=0x01000000; 520=0x20000 |
| animated pattern | same exact avcC configuration/dimensions/fps/audio, higher video complexity | 20=21, 24=21 (both previously 1) | 148=12370 |
| 25 fps | 10→25 fps, source H.264 level becomes 11 | 20=2, 24=2; 36=11; 44=25000; 56=25000 | no other measured difference |
| 2 s | video/audio duration 1→2 s | unchanged | duration 40=2000 vs 1000 |
| mono 22.05 kHz | audio stereo→mono, AAC rate changes | unchanged | audio bitrate 56=0 vs 2; channel word 520=0x10000 vs 0x20000 |
| 224×144 | source dimensions and level change | 0=144, 4=224, 36=11 | 148=754 |
| constrained baseline | source AVC profile High→Constrained Baseline | 32=66 vs 100; 52=0 vs 256 | no other measured difference |
| SAR 4:3 | non-square sample aspect ratio, same coded dimensions | unchanged | 148=503; 368=0x01000001 |

Thus dimensions, AVC profile/level, the observed integer frame-rate pair,
duration and audio channels are independently controlled. Descriptor 20/24
are **not** aspect ratio: they change with identical source AVC configuration
but different visual pattern, while changing the source SAR leaves those
descriptor words unchanged. Header 148 is likewise content- and
geometry-dependent; its meaning and derivation are not established.
The altered SAR flag 368 and profile-linked word 52 are evidence only,
not a generalized encoding policy. Nonzero audio bitrate is not total video
bitrate; changing the animated video pattern did not change native bitrate 56.

## Safety decision and next proof

Do not copy the base descriptor or hardcode opaque header words for another
source, even when dimensions, AVC profile, level, AAC settings and fps match.
The animated-color control disproves that assumption. A production
movie-reference writer is still blocked pending independent derivation of
content-dependent fields or rigorous proof that a specific omitted/default
representation is valid and reopens without repair or metadata/category loss.
Current native scanner must continue rejecting unsupported nonmusic MP4 kinds
instead of silently producing Music occurrences.

A future narrow parser must validate bounded actual local MP4 atom structure,
explicit media category, exactly the proven unprotected video/audio streams,
sample tables, self-contained references, AVC configuration, AAC profile,
timing and any proved descriptor fields; refuse unknown/encrypted/unsupported
tracks, complex edit lists and unverified metadata. Any candidate must use
fresh independent identities, preserve existing raw tracks/associations and
every original ordinary playlist/occurrence, change only the proved master
and movie memberships, reproject exact metadata and then pass genuine iTunes
initial and append reopen/export tests. Source files must remain untouched.
The earlier fixture-specific silent-video scratch construction and this
genuine read-only import experiment are not that production proof.

Local evidence artifacts (not committed proprietary ITL files): the exact
synthetic `video-variant-controls.itl`, genuine XML export, independently
unwrapped payload, and eight generated-input SHA-256 records. The original
prior synthetic Wine active library was restored after the experiment.

### Bounded follow-up comparison (same eight generated files, no new import)

The local ffprobe video packet inspection provided exact counts and byte
sums. All controls had one sync/keyframe (first packet); all used the
observed CFR indicated by the source stream. These are not more genuine
native acceptance tests.

| Variant | Video packets | Sum bytes | Max packet bytes | Stream packet-derived bitrate (bit/s) | Source SAR |
|---|---:|---:|---:|---:|---|
| base | 10 | 886 | 747 | 7088 | 1:1 |
| animated | 10 | 9846 | 3156 | 78768 | 1:1 |
| 25 fps | 25 | 1101 | 746 | 8808 | 1:1 |
| 2 s | 20 | 1040 | 747 | 4160 | 1:1 |
| mono | 10 | 886 | 747 | 7088 | 1:1 |
| larger dimensions | 10 | 892 | 752 | 7136 | 1:1 |
| constrained baseline | 10 | 790 | 699 | 6320 | 1:1 |
| alternate SAR | 10 | 886 | 747 | 7088 | 4:3 |

The base and animated source have byte-identical avcC configuration (same
including SPS/PPS), and differ in video btrt (7088 versus 78768).
The alternate SAR source has exactly the same packet-size sequence as the
base, but a changed pasp/SPS aspect ratio and native header148 (405 to 503).
Therefore neither a simple packet count, keyframe count nor a packet-size-only
function determines header148. The descriptor 20/24 words correlate with
complexity/bitrate for these examples, but no exact scaling rule was proved;
do not invent one from eight data points. The inspected btrt/pasp atoms,
video timing and packet measurements support the same conservative blocker,
not a writer implementation.
