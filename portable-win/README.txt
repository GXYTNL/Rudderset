Rudderset portable Windows builds (cross-compiled on Linux)

- Rudderset.exe — Tauri 2 desktop GUI (x86_64-pc-windows-gnu)
- WebView2Loader.dll — companion loader
- Rudderset-Setup-0.1.5.exe — simple NSIS installer (makensis)

Rebuilt 2026-12-28 Asia/Shanghai (v0.1.5 local build; not pushed).
Security & honesty fixes in 0.1.5:
- Removed dev-only rudderset-server.exe from installer and portable zip.
- Implemented --minimized startup, rudderset:// deep-link CLI routing, and real Start Menu .lnk creation/removal.
- Win+I takeover implemented for real: enabling it installs a reversible WH_KEYBOARD_LL hook in the desktop process so Win+I brings Rudderset to the foreground; status shows taken over only while the hook is active; preference restored on next launch.
- Windows Update pause options include 90 days and indefinite pause again (same as 0.1.4; indefinite pause writes the recoverable Policies\Microsoft\Windows\WindowsUpdate\AU\NoAutoUpdate overlay). Added delete-on-restore for originally absent registry/Policy values.
Not run on real Windows. Never touches SystemSettings.exe / user PC.
