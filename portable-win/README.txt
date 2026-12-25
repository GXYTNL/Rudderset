Rudderset portable Windows builds (cross-compiled on Linux)

- Rudderset.exe
  Tauri 2 desktop GUI (webview). This is the real settings app UI.
  Target: x86_64-pc-windows-gnu
  Built with rustc 1.101 / tauri 2.13.1

- rudderset-server.exe
  Console HTTP backend only. Not the GUI.

Installer (NSIS/MSI): not produced here — makensis is not installed on this build host.

Run Rudderset.exe on Windows 11 x64. WebView2 runtime is required (usually preinstalled on Win11).
