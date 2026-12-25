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

Rebuilt 2026-12-25 21:41 Asia/Shanghai (local upgrade; not pushed).
Catalog 262: Native 174 / Managed 64 / ReadOnly 19 / Uri 3 / AppPreference 1 / Unsupported 1.
Added this round: battery percentage on taskbar; mouse pointer trails / hide while typing / Ctrl sonar; auto accent from background; wallpaper fit; notification sound; virtual desktop taskbar + Alt+Tab filters; default terminal app.
Skipped (honesty): time zone/DST; Start recently added apps; country/region GeoID beyond LocaleName; touchpad detail beyond existing item; Explorer preview pane.
Focus assist / focus sessions / Xbox networking: still honest URI.
Not run on real Windows. Never touches SystemSettings.exe / user PC.
