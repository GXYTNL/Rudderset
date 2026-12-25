Rudderset portable Windows builds (cross-compiled on Linux)

- Rudderset.exe — Tauri 2 desktop GUI (x86_64-pc-windows-gnu)
- WebView2Loader.dll — companion loader
- rudderset-server.exe — console HTTP backend only
- Rudderset-Setup-0.1.0.exe — simple NSIS installer (makensis)

Rebuilt 2026-12-25 Asia/Shanghai (local upgrade; not pushed).
Catalog 381: Native 293 / Managed 64 / ReadOnly 19 / Uri 3 / AppPreference 1 / Unsupported 1.
Desktop UX: HomeDashboard recent operation history cards, dynamic catalog summary counts, compact-mode dashboard spacing.
Added (+8 Native): default printer management (LegacyDefaultPrinterMode); regional format (iFirstDayOfWeek, sShortTime, sShortDate, iMeasure); Magnifier ZoomIncrement; Remote Assistance (fAllowToGetHelp); ProxyOverride <local> bypass.
URI remainders: focus assist / focus sessions / Xbox networking.
Not run on real Windows. Never touches SystemSettings.exe / user PC.
