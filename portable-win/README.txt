Rudderset portable Windows builds (cross-compiled on Linux)

- Rudderset.exe — Tauri 2 desktop GUI (x86_64-pc-windows-gnu)
- WebView2Loader.dll — companion loader
- rudderset-server.exe — console HTTP backend only
- Rudderset-Setup-0.1.0.exe — simple NSIS installer (makensis)

Rebuilt 2026-12-25 Asia/Shanghai (local upgrade; not pushed).
Catalog 373: Native 285 / Managed 64 / ReadOnly 19 / Uri 3 / AppPreference 1 / Unsupported 1.
Hygiene: 0 Linux compiler warnings; chunked build_catalog_items() to prevent debug stack overflow; fixed duplicate/missing #[test] in history_restore.rs.
Added (+7 Native): WU continuous innovation & metered download; Magnifier invert colors & smooth edges; Narrator UserVerbosityLevel; Privacy app launch tracking (Start_TrackProgs) & website language list access (HttpAcceptLanguageOptOut).
URI remainders: focus assist / focus sessions / Xbox networking.
Not run on real Windows. Never touches SystemSettings.exe / user PC.
