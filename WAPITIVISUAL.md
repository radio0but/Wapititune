# WapitiVisual (experimental)

A separate visualizer window for the current Wapititune player, under Affichage → WapitiVisual (Ctrl+T). Four original visual styles: Aurore (twisting auroral rings), Nébuleuse (elliptical light orbits), Kaléidoscope (radial refracted lattice), Harmoniques (flowing filaments). F toggles fullscreen, N cycles styles, Escape leaves fullscreen / hides the window. The transport and volume control the existing player; hiding the window does not stop playback. Pause freezes the animation.

## Signal and rendering

The visualizer uses Qt 6.8+ QAudioBufferOutput on the existing QMediaPlayer exclusively; it never opens a microphone, audio file, independent decoder, device or network stream. The tap attaches when shown and detaches when hidden. The decoded PCM is normalized, bounded to a 1024-frame Hann-window FFT, split into 30–260, 260–2600 and 2600–18000 Hz bands, and smoothed at 30 Hz. No raw audio is saved; no fake reactive amplitude is synthesized. Silence decays. Qt versions without the playback buffer API show a signal-unavailable indicator.

An original GLSL fragment shader is bundled as a Qt Shader Baker binary; source and all visual formulas are included under AGPL. Rebuild it with installed Qt shader tools:

```sh
/usr/lib/qt6/bin/qsb --qsbversion 64 --glsl "100 es,120,150" -o qt-desktop/assets/shaders/wapitivisual.frag.qsb qt-desktop/assets/shaders/wapitivisual.frag
```

Qt Quick GPU renders the shader, with a separate reduced Canvas fallback if Qt is using its software renderer. Shader blur/glow is bounded; no hard full-screen flashes. No proprietary Apple code, artwork or visualizer assets.

## Validation

`python3 qt-desktop/tests/wapitivisual.py` against compiled debug CLI and Qt binaries runs only fabricated diagnostic sine-band audio in a temporary library, with Qt AudioOutput explicitly muted. It checks actual PCM bass/mid/treble response, pause freeze, four separate captures, and hiding without changing the playing track. Run within a private device/network namespace for acceptance. Real GPU/compositor and audio-device validation are separate from software rendering; the visualizer does not promise audio buffer support on non-FFmpeg Qt multimedia backend configurations.
