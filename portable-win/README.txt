Rudderset portable Windows builds (cross-compiled on Linux)

- Rudderset.exe — Tauri 2 desktop GUI (x86_64-pc-windows-gnu)
- WebView2Loader.dll — companion loader
- rudderset-server.exe — console HTTP backend only
- Rudderset-Setup-0.1.2.exe — simple NSIS installer (makensis)

Rebuilt 2026-12-25 Asia/Shanghai (local upgrade; not pushed).
Catalog 400: Native 312 / Managed 64 / ReadOnly 19 / Uri 3 / AppPreference 1 / Unsupported 1.
Search & CommandPalette: color-coded status badges, 需管理员 badge, live current value + source hint, ArrowUp/ArrowDown/Enter keyboard nav in Ctrl+K, compact-density search rows.
Added (+11 Native): power & sleep button actions AC/DC (powercfg SUB_BUTTONS); long time/date formats (sTimeFormat, sLongDate); StickyKeys SKF_TRISTATE/SKF_TWOKEYSOFF & MouseKeys MKF_MODIFIERS/MKF_REPLACENUMBERS via SPI; desktop show icons (HideIcons).
URI remainders: focus assist / focus sessions / Xbox networking.
Not run on real Windows. Never touches SystemSettings.exe / user PC.
