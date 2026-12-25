Rudderset portable Windows builds (cross-compiled on Linux)

- Rudderset.exe — Tauri 2 desktop GUI (x86_64-pc-windows-gnu)
- WebView2Loader.dll — companion loader
- rudderset-server.exe — console HTTP backend only
- Rudderset-Setup-0.1.0.exe — simple NSIS installer (makensis)

Rebuilt 2026-12-25 Asia/Shanghai (local upgrade; not pushed).
Catalog 366: Native 278 / Managed 64 / ReadOnly 19 / Uri 3 / AppPreference 1 / Unsupported 1.
Desktop UX: compact density toggle (.density-compact, persisted), side-by-side category split view, enhanced operation history status filters & restore clarity.
Added (+8 Native): gaming capture fps/quality/cursor/max-duration (QWORD 100ns); text cursor indicator size; mouse snap-to-default-button (SPI); multilingual text suggestions; space after suggestion.
URI remainders: focus assist / focus sessions / Xbox networking.
Not run on real Windows. Never touches SystemSettings.exe / user PC.
