; Rudderset portable installer (cross-built on Linux)
; MIT OR Apache-2.0
Unicode true
Name "Rudderset"
OutFile "Rudderset-Setup-0.1.0.exe"
InstallDir "$LOCALAPPDATA\Rudderset"
RequestExecutionLevel user
SetCompressor /SOLID lzma
ShowInstDetails show

Page directory
Page instfiles

Section "Install"
  SetOutPath "$INSTDIR"
  File "Rudderset.exe"
  File /nonfatal "WebView2Loader.dll"
  File /nonfatal "rudderset-server.exe"
  File /nonfatal "README.txt"
  CreateDirectory "$SMPROGRAMS\Rudderset"
  CreateShortCut "$SMPROGRAMS\Rudderset\Rudderset.lnk" "$INSTDIR\Rudderset.exe"
  CreateShortCut "$DESKTOP\Rudderset.lnk" "$INSTDIR\Rudderset.exe"
  WriteUninstaller "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Rudderset" "DisplayName" "Rudderset"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Rudderset" "UninstallString" "$INSTDIR\Uninstall.exe"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Rudderset" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Rudderset" "Publisher" "GXYTNL"
  WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Rudderset" "DisplayVersion" "0.1.0"
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\Rudderset.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\rudderset-server.exe"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\Rudderset\Rudderset.lnk"
  RMDir "$SMPROGRAMS\Rudderset"
  Delete "$DESKTOP\Rudderset.lnk"
  DeleteRegKey HKCU "Software\Microsoft\Windows\CurrentVersion\Uninstall\Rudderset"
SectionEnd
