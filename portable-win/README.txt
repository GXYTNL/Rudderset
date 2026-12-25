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

Rebuilt 2026-12-25 22:30 Asia/Shanghai (local upgrade; not pushed).
Catalog 343: Native 255 / Managed 64 / ReadOnly 19 / Uri 3 / AppPreference 1 / Unsupported 1.
Honesty retitles: devices.touchpad_uri → LeaveOnWithMouse; accessibility.captions → CaptionsOn live captions.
Added this round: touchpad cursor speed/sensitivity; three/four-finger tap & swipe; background type + slideshow interval; Start recently added apps; magnifier view mode.
Skipped (honesty): pointer color (needs cursor file regen); lock-screen bg on sign-in (SID HKLM); lock-screen status apps; night light strength/schedule.
Focus assist / focus sessions / Xbox networking: still honest URI.
Not run on real Windows. Never touches SystemSettings.exe / user PC.
