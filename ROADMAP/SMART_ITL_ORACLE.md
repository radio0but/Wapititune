# Native iTunes smart-playlist research (12.10.11.2 only)

Status: laboratory evidence plus a tightly bounded native static creation engine on the independent development branch. Qt source integration is separate; live updating and general rule editing remain unsupported. No physical Apple
hardware, personal ITL, audio collection, proprietary source code, or device
pairing was involved. The genuine iTunes UI ran in a separate virtual Wine
namespace with three generated one-second silent WAV test files and a
separate independent synthetic library. No live device or production writer
was modified. Apple's own terminology/behavior reference is
[Create, delete, and use Smart Playlists in iTunes on PC](https://support.apple.com/guide/itunes/create-delete-and-use-smart-playlists-itns3001/windows).

## Genuine authored definitions and read-only projection

Initial synthetic tracks: A = Rock, 1980, 80/100; B = Jazz, 2005, 100/100;
C = Rock, 2010, 40/100. Two unrelated ordinary lists contain A–B–A and B–C.
Using genuine iTunes 12.10.11.2's File > New > Smart Playlist dialog, create:

| Rule (Match music, no limit) | Live updating | Stored ordered membership |
|---|---:|---|
| Genre is Rock | yes | A,C |
| Genre is Rock | no | A,C |
| Rating is greater than three displayed stars | yes | A,B |
| Year is greater than 2000 | no | B,C |

The genuine exported XML organized all four as smart playlists. Its
Smart Info and Smart Criteria blobs match the native `0x66` and `0x65`
data-field payloads byte-for-byte. Generic record flags `miph` physical
24 are `0x00010001`, with both folder flags clear; physical 3188 is
`0x100`. The genuine record also contains two view descriptors `0x69`.
These are not required in the independently generated candidate below.

Existing version-gated direct ITL reader preserves Smart Info and Smart
Criteria as opaque base64 data, names, persistent IDs, parent relationships,
and stored ordered membership. Both the before and after genuine ITL/XML
pairs report `playlist_identity_order_candidate=true`, 20 ITL / 17 XML
playlists (three internal system omissions), zero rule, membership,
hierarchy, name or track-identity mismatches. The reader does not interpret
or evaluate the underlying binary rule set. The historical vendor parser
also recognizes a legacy SmartPlaylistXml subtype, but this experiment
only validates the exact 12.10.11.2 envelope. Unsupported header versions
continue to be refused for direct preview.

## Observed encoding (not a general rule grammar)

All integer fields below are big-endian and relative to the specified
payload or subrecord unless explicitly stated. No Apple proprietary code
was used. Only the bounded observed structures were independently encoded.

* Smart Info: 112 bytes. Two otherwise identical Genre is Rock definitions
  differ **only** at byte 0 (1 = live; 0 = static). In the tested no-limit,
  Match music setup, nonzero bytes other than 0 were 1=1, 3=3, 7=2,
  11=25, 19=7. Do not infer other modes from this limited evidence.
* Criteria: top-level `SLst` starts at 0; header length 136, word 4 =
  `0x00010001`, rule count at 8, group operator at 12 (`0` for all and
  `1` in the observed hidden disjunction only). The single visible rule
  is wrapped in two groups, not a bare criterion. A nested rule header
  has length 56, word 4 = 1, word 8 = `0x01000000`, payload size at 52.
* Top-level conjunction has a hidden two-rule group at offset 192 with
  disjunction word 12=1 and two numeric rules field `0x3c`, action 1,
  values 1 and 0x20. This wrapper appeared in all four observed **Match
  music** criteria. The exact semantics of these hidden media values
  are not independently verified; do not reuse for TV/video/podcast.
* Second nested group begins at offset 632 in all four single-rule
  exemplars; visible leaf begins at offset 768. Genre is field 8,
  operation `0x01000001`, byte length at +52 and UTF-16BE text at +56
  (Rock: 8 bytes; criterion length 832). Numeric Year field 7 / Rating
  field 25, strict greater-than action `0x10`; 124-byte numeric leaf
  has payload size 68 at +52, values duplicated as BE u64 at +56/+80,
  words +76/+100 equal 1. Criterion length 892. Year >2000 has value
  2000. The three-star-looking rating threshold is **69**, not 60;
  the UI only offers equality/inequality/greater/less/range, not a
  direct >= operator. Half-star and boundary semantics are unverified,
  so no general conversion is authorized.

## Live versus static: actual metadata edit in genuine iTunes

Changed synthetic A's year to 2020 and rating to 40 using the genuine
Song Info UI; after save/close the genuine ITL showed the new values,
and reopening/exporting again confirmed:

* A = 2020, rating 40; B/C metadata unchanged.
* Live rating playlist kept its PID/rule and changed `[A,B]` to `[B]`.
* Static Year >2000 retained original `[B,C]` despite A now qualifying.
* Both genre lists stayed `[A,C]`; their genre input was not changed.
* Exact parser comparison against post-edit genuine XML still has zero
  rule/membership/hierarchy/name mismatches.

This confirms native iTunes reevaluates a live list and preserves a frozen
static list on metadata change. Wapititune does **not** implement this
native live evaluation: correct reevaluation must be validated across
metadata, append, deletion, sort, media scope, limits and dependent folder
unions, and must never pretend opaque historical criteria are understood.

## Independent static writer feasibility (laboratory only)

Starting from the independent synthetic three-track library (not an
Apple-authored playlist record), an isolated Python experiment assembled
new headers, typed fields, criteria groups and occurrence records from
observed positions. It first independently regenerated the genuine
Genre Rock, Year >2000 and numeric threshold 69 criteria byte-for-byte
and the static Info exactly. It then generated two **distinct** new
static rules, with freshly generated playlist and occurrence IDs:

* `Lab Independent Genre Jazz` — exact Genre is Jazz, B.
* `Lab Independent Year 1990` — exact Year >1990, B,C.

Only the main playlist section and envelope counts changed; no personal
or pre-existing media bytes were copied into the candidate. The minimal
3500-byte `miph` with `0x64` title, `0x66` static info, `0x65` criteria and
empty `0x6c` field, ordinary flags, `3188=0x100`, no folder flag and
independent occurrences omitted the two view records. Genuine legacy
iTunes opened both as gear-icon smart playlists. Its Edit Rules dialogs
showed the exact expected visible predicates, Match music and Live
updating unchecked; canceling left data unchanged. Genuine exported XML
matched both newly generated persistent IDs, exact Smart Info and Smart
Criteria SHA-256, ordered membership by track PID, original library PID,
all three track PIDs, and pre-existing A–B–A/B–C ordinary list PIDs and
occurrences. The source remained unchanged. This demonstrates a minimal
version-specific **static single-rule** constructor is realistic.

## Bounded native static creation engine proof

Additional genuine iTunes equality test on eleven synthetic records:
Genre is Rock included Rock, rock, ROCK; excluded Röck, Rock with
trailing space, R-ock, R ock, Pop/Rock, Hard Rock, Rock & Roll, and
missing genre. The native constructor supports this tested ASCII
case-insensitive exact comparison only and refuses Genre creation if
any existing genre is non-ASCII (unverified collation). Year > a valid
integer threshold is independent of genre. No rating rule is offered:
its exact boundary/half-star behavior remains insufficiently proven.

The separate development engine `NativeEdit::CreateStaticSmartPlaylist`
requires `accept_frozen:true`, exactly one `GenreIs` or
`YearGreaterThan` typed criterion, independently owned 12.10.11.2 source
and existing exact revision/ownership transaction. It evaluates current
known independent audio metadata in native track-record order, generates
unique membership and explicit static descriptors, and validates original
raw track/list digests and byte-accurate canonical rules. All existing
occurrence/track/library PIDs, previous backup and schema2 immutable
managed-copy ledger remain protected. Static descriptors are accepted
only when their exact structural representation is recognized; no
existing static list can be renamed, moved, deleted, have its members or
criterion altered, or be refreshed by this limited editor. Native append
and track metadata updates leave the frozen membership unchanged.

Actual production CLI transaction in private lab created Genre is Jazz
(B), Year >1990 (B,C), Year >3000 (empty); then changed A from Rock/1980
to Jazz/2020. Genuine iTunes opened all three as smart gear lists and
exported identical new list PIDs, Smart Info/Criteria bytes and ordered
members, with A still absent despite matching the new metadata. Empty
static list remained present. Library PID, all three track PIDs, the
unrelated two ordinary list PIDs and A–B–A/B–C occurrences matched.
Dedicated tests cover acknowledgement, stale/unsupported edit refusal,
ASCII case matching, Unicode refusal, snapshot stability after matching
later append/metadata change, exact previously measured blob SHA-256,
and refusal to adopt tampered live/unknown descriptors. The schema2
managed append regression also exercises static creation and verifies
continued unchanged ledger authority.

There is no live reevaluation, arbitrary rule editing, refresh, or
native smart device synchronization. Reject unknown operators,
source-authored/historical smart rules, nested visible combinations,
limits, dates, playlist references until individually proven. The only
supported interaction is explicit creation of a **liste intelligente
figée, ne s’actualise pas automatiquement**.

## Preview-bound Qt interaction (separate acceptance step)

The dedicated menu/dialog is explicitly titled **Liste intelligente figée**
and warns that it **ne s’actualise pas automatiquement**. Its only available
criteria are Genre est (ASCII) and Année supérieure à. The read-only
preview computes current member count, binds exact canonical source path,
ITL hash, marker/ledger digest, rule, name and ordered membership to a
review token. Changing any of them or switching library requires a fresh
preview; the apply path verifies the token again and reuses the exact
marker/hash/backup transaction. No writes occur on preview, refusal, or
unchecked confirmation. Existing native smart rules remain protected;
ordinary local smart list UI is unchanged.

The dedicated engine test verifies count, name/rule mismatch, unconfirmed
apply, historical copy refusal, stale prior revision/marker token, and
valid reviewed commit. The source-only Qt smoke recipe
`python3 qt-desktop/tests/native_itl_static_smart.py` exercises the
preview button, explicit checkbox, stale/unsupported refusal, creation,
frozen membership after metadata change, and historical read-only
copy in isolated generated-silence fixtures. Run after integrated debug
CLI and Qt build; no hardware or network is needed. Runtime Qt acceptance
remains pending until that consolidated binary smoke passes.
