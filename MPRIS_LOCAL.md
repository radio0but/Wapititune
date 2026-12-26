# Local Plasma media controls (MPRIS v2.2)

Wapititune exports the standard `org.mpris.MediaPlayer2` and
`org.mpris.MediaPlayer2.Player` interfaces on the **local Unix session bus**,
using its already linked Qt D-Bus module and the one existing Qt Multimedia
player. No new dependency, audio player, network connection, audio routing,
device synchronization or desktop settings change. On desktop sessions
(xcb/Wayland), an unavailable session bus simply disables this facade.
First instance requests `org.mpris.MediaPlayer2.Wapititune`, other
instances request a process-specific suffix without taking over a name.
The name/object are unregistered on destruction. Set
`WAPITITUNE_MPRIS=0` when launching to disable local media controls.

- Current *loaded* track metadata only: opaque per-occurrence object ID,
  title, artist, album and duration; no path, URI, art file, library,
  playlist/history or account data. Other local apps on the same session
  bus can read this standard metadata; nothing is uploaded.
- No track is automatically loaded or played by MPRIS startup or an initial
  remote Play. After the user explicitly loads a track, Play/Pause/
  PlayPause/Stop, Previous/Next (existing queue/playback scope), volume,
  shuffle/repeat, and supported seek are available. Next/Previous preserve
  paused/stopped state without briefly starting audio; stale SetPosition
  object IDs are ignored. Position/duration use microseconds as required.
  Controls are conservatively gated by actual loaded state, valid
  playback scope/history, app busy/transition and seekability. A remote
  URI open is refused; no outside file is opened from the bus.
- Raise requests the existing window to activate; normal compositor rules
  still apply. Quit, fullscreen, arbitrary playback speed, tracklist and
  playlist management are not exposed. Fixed rate 1.0. Property change
  signals exclude continuously changing Position; Seeked is emitted for
  explicit seeks. Main transport controls and global menu stay unchanged.

Primary specifications:
[MPRIS v2.2](https://specifications.freedesktop.org/mpris/latest/),
[Player interface](https://specifications.freedesktop.org/mpris/latest/Player_Interface.html),
[Root interface](https://specifications.freedesktop.org/mpris/latest/Media_Player.html),
[Qt 6 QDBusVirtualObject](https://doc.qt.io/qt-6/qdbusvirtualobject.html).

## Isolated tests

`python qt-desktop/tests/mpris_private_bus.py bridge` compiles only a tiny
independent Qt adapter probe and uses an actual muted Qt Multimedia player
with original synthetic silent WAVs. Run under a private temporary Unix
D-Bus session (`dbus-run-session`) in an isolated bwrap namespace without
network, audio/USB devices, or a physical display. Test passed: metadata
types/no path, stopped initial state, explicit Play/Pause/PlayPause,
paused Next and stopped Previous, stale seek ignored, current seek plus
Seeked signal, volume/shuffle/repeat, remote URI refusal, no Position
property spam, file hashes unchanged, service name gone on exit.
The actual combined desktop C++ header passed syntax check; QML/Python
source syntax checks passed. This standalone player fixture is not a
claim of complete app/Plasma widget validation.

`python qt-desktop/tests/mpris_private_bus.py app` is the guarded full-Qt
app smoke recipe for the next integrated binary. It creates only two
silent media files and a disposable local catalog, uses the existing
offscreen marker+catalog fixture gate, verifies initial remote Play
cannot select/play anything, then explicitly requests a synthetic local
selection and exercises the same D-Bus controls. This app mode passed on the integrated native Qt executable in the same isolated private D-Bus session, exit 0, including no startup selection/play, paused/stopped navigation, stale seek, Seeked/property signals, URI refusal and unchanged media/catalogue hashes. Do not run on the real user's
session bus or actual library. Physical Plasma media-widget and key
verification remains a later family test; no auto-play or system widget
was exercised during development.
