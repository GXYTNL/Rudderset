Rudderset portable Windows builds (cross-compiled on Linux)

- Rudderset.exe — Tauri 2 desktop GUI (x86_64-pc-windows-gnu)
- WebView2Loader.dll — companion loader
- Rudderset-Setup-0.1.5.exe — simple NSIS installer (makensis)

Rebuilt 2026-12-28 Asia/Shanghai (v0.1.5 local build; not pushed).
Security & honesty fixes in 0.1.5:
- Removed dev-only rudderset-server.exe from installer and portable zip.
- Implemented --minimized startup, rudderset:// deep-link CLI routing, and real Start Menu .lnk creation/removal.
- Removed fake Win+I hotkey takeover claim (marked Unsupported; Windows Explorer reserves Win+I).
- Removed Windows Update "indefinite pause" Policies\WindowsUpdate\AU\NoAutoUpdate write; added delete-on-restore for originally absent registry/Policy values.
Not run on real Windows. Never touches SystemSettings.exe / user PC.
