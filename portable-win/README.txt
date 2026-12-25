Rudderset portable Windows builds (cross-compiled on Linux)

- Rudderset.exe
  Tauri 2 desktop GUI (webview). This is the real settings app UI.
  Target: x86_64-pc-windows-gnu
  Built with rustc / tauri 2

- WebView2Loader.dll
  Companion loader copied next to the GUI when present.

- rudderset-server.exe
  Console HTTP backend only. Not the GUI.

- Rudderset-Setup-0.1.0.exe
  Simple NSIS installer (current-user, Start Menu + Desktop shortcuts).
  Built with makensis on Linux; not the full Tauri/WiX MSI pipeline.

Run Rudderset.exe on Windows 11 x64. WebView2 runtime is required (usually preinstalled on Win11).

Rebuilt 2026-12-25 22:13 Asia/Shanghai (local upgrade; not pushed).
Catalog 318: Native 230 / Managed 64 / ReadOnly 19 / Uri 3 / AppPreference 1 / Unsupported 1.
Added this round: tips/setup suggestions; silent suggested apps; taskbar chat; filter/sticky/toggle key extras; mouse keys speed/accel; mouse pointer scheme.
Honesty: time.typing_uri retitled as physical-keyboard text suggestions (still Native toggle).
Skipped (honesty): night light strength/schedule; background type/slideshow; Start recently added; touchpad sensitivity/cursor speed/on-off; three/four-finger gestures; pointer color; lock-screen status apps.
Focus assist / focus sessions / Xbox networking: still honest URI.
Not run on real Windows. Never touches SystemSettings.exe / user PC.
