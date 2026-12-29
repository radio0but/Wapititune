# WapitiTune icon system — QA 2026-12-28

60 original functional SVG icons + four neutral artwork placeholders, embedded
in the existing Qt resource file. Original application logo and all action
handlers stay unchanged. Migrated transport, window controls, navigation,
library/sidebar, playlist types, playlist mode toggles, AI/inbox settings,
mini-player, Cover Flow and visualizer transport. Other icons are available for
future integration; not every text button is converted into an icon.

Verified:
- SVG XML, 24×24 viewBox and all 64 resource aliases.
- Actual local Qt compilation, no new dependencies; 1416 English translations.
- Actual offscreen 32,000-track/104-playlist UI: types, navigation, folder/back,
  search, order, persistent view and bounded summary cards (two independent launches).
- Actual 36,000-track WapitiFlow virtual desktop test: seven distinct synthetic
  artwork colors and correct center artwork; sources unchanged.
- Actual Qt transport on silent generated FLAC, Ogg, ALAC and WAV:
  play/pause/seek/resume, all source hashes unchanged.
- Light runtime screenshot inspected visually; dark icon samples inspected on
  the vector sheet. Real KDE dark theme / installed Flatpak not tested.

The reusable SVG kit is included in the source under `qt-desktop/assets/icons/`.
No real library, device synchronization, package publication or system installation.
