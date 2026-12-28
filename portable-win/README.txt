Rudderset portable Windows builds (cross-compiled on Linux)

- Rudderset.exe — Tauri 2 desktop GUI (x86_64-pc-windows-gnu)
- WebView2Loader.dll — companion loader
- Rudderset-Setup-0.1.6.exe — simple NSIS installer (makensis)

Rebuilt 2026-12-28 Asia/Shanghai (v0.1.6 local build; not pushed).
Windows Update in-app replacement:
- update.windows_update_uri now uses WUA COM to check, list, and install ALL pending updates inside Rudderset (not UsoClient / System Settings as the primary path).
- Status shows 已是最新 / 有 N 个更新 / 未检查 / 错误; per-update Install and Install all.
- update.history_uri shows a readable recent-history list in-app.
Keeps 0.1.5 work: Win+I real hook, pause 90d/indefinite, CLI/shortcuts, no rudderset-server in packages.
Not run on real Windows. Never touches SystemSettings.exe / user PC.
