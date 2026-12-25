Rudderset portable Windows builds (cross-compiled on Linux)

- Rudderset.exe — Tauri 2 desktop GUI (x86_64-pc-windows-gnu)
- WebView2Loader.dll — companion loader
- rudderset-server.exe — console HTTP backend only
- Rudderset-Setup-0.1.0.exe — simple NSIS installer (makensis)

Rebuilt 2026-12-25 Asia/Shanghai (local upgrade; not pushed).
Catalog 358: Native 270 / Managed 64 / ReadOnly 19 / Uri 3 / AppPreference 1 / Unsupported 1.
Fixes: solid-color no longer forces BackgroundType; visual_alerts uses SoundSentry; clipboard_sync / mouse_pointer_size hints corrected.
Added: notification duration; narrator autostart/shortcut; clipboard suggested actions; search highlights; text cursor thickness; horizontal scroll; taskbar touch-keyboard icon.
URI remainders: focus assist / focus sessions / Xbox networking.
Not run on real Windows. Never touches SystemSettings.exe / user PC.
