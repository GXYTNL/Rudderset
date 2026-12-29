Rudderset 0.1.7 (Windows 11 x64)
================================
Open-source Windows 11 Settings & Advanced Management tool (MIT OR Apache-2.0).

Files:
- Rudderset.exe — standalone desktop application (requires WebView2 Runtime, pre-installed on Windows 11)
- WebView2Loader.dll — WebView2 loader
- Rudderset-Setup-0.1.7.exe — NSIS user-level installer (no admin required)

0.1.7 Highlights:
- All 6 replaceable external jumps moved in-app (0 URI-jump items remaining):
  1. Focus Assist / Do Not Disturb & Focus Session timer (auto-DND)
  2. Xbox Networking diagnostics & one-click Teredo/service repair
  3. Installed Fonts & Font Manager (live preview, per-user install/uninstall)
  4. In-app Disk Cleanup (real byte-size scan & selectable clean)
  5. In-app Troubleshooters (Network, Audio, Windows Update, Bluetooth, Print Spooler)
  6. Multiple Displays projection via direct Win32 QueryDisplayConfig / SetDisplayConfig
- In-place Apps > Startup (direct ON/OFF switches via StartupApproved) and Apps > Installed apps (search + uninstall).
- Windows 11 subcategory alignment & categoryNav.ts grouping collision fix.
- Full Simplified Chinese & English UI.
