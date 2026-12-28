Rudderset portable Windows builds (cross-compiled on Linux)

- Rudderset.exe — Tauri 2 desktop GUI (x86_64-pc-windows-gnu)
- WebView2Loader.dll — companion loader
- Rudderset-Setup-0.1.6.exe — simple NSIS installer (makensis)

Rebuilt 2026-12-28 Asia/Shanghai (v0.1.6 combined; HEAD 585bd03; not pushed).

Combined 0.1.6 contents:
1) In-app Windows Update (WUA): check / list / install pending updates inside Rudderset;
   status shows 已是最新 / 有 N 个更新; system Settings page is fallback only.
2) Full uninstall cleanup: Uninstall runs Rudderset.exe --uninstall-cleanup then removes
   HKCU\Software\Rudderset, HKCU\Software\NewSettings, Classes\rudderset, Run\NewSettings,
   Start Menu/Desktop shortcuts, %APPDATA%\dev.gxyt.rudderset and %LOCALAPPDATA%\dev.gxyt.rudderset.
3) Safe in-app self-update: download setup from GitHub Release, close app, run installer,
   heal protocol/startup paths after upgrade.

Keeps 0.1.5 work: Win+I real hook, pause 90d/indefinite, CLI/shortcuts.
NO rudderset-server.exe in packages.
Not run on real Windows. Never touches SystemSettings.exe / user PC during packaging.
