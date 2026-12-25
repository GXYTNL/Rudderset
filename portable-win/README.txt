Rudderset portable Windows builds (cross-compiled on Linux)

- Rudderset.exe
  Tauri 2 desktop GUI (webview). This is the real settings app UI.
  Target: x86_64-pc-windows-gnu
  Built with rustc 1.101 / tauri 2

- WebView2Loader.dll
  Companion loader copied next to the GUI when present.

- rudderset-server.exe
  Console HTTP backend only. Not the GUI.

- Rudderset-Setup-0.1.0.exe
  Simple NSIS installer (current-user, Start Menu + Desktop shortcuts).
  Built with makensis on Linux; not the full Tauri/WiX MSI pipeline.

Run Rudderset.exe on Windows 11 x64. WebView2 runtime is required (usually preinstalled on Win11).

Rebuilt 2026-12-25 night Asia/Shanghai (local upgrade; not pushed).
Catalog 210: Native 124 / Managed 62 / ReadOnly 19 / Uri 3.
Advanced sharing: in-app discovery/fileshare/publicfolder/password with readback; open is fallback only.
Search Windows: WorkingSetRules include/exclude in-app; srchadmin open is fallback.
Adapter advanced: NetAdapterBinding IPv4/IPv6 + common bindings in-app.
