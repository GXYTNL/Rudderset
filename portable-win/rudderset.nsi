; Rudderset Modern UI 2 Installer (cross-built on Linux)
; MIT OR Apache-2.0

Unicode True
XPStyle on
ManifestDPIAware true
ManifestSupportedOS all

!include "MUI2.nsh"

!define APP_NAME "Rudderset"
!define APP_VERSION "0.1.0"
!define APP_PUBLISHER "GXYTNL"
!define APP_EXE "Rudderset.exe"
!define UNINSTALL_REG_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\Rudderset"

Name "${APP_NAME} ${APP_VERSION}"
OutFile "Rudderset-Setup-${APP_VERSION}.exe"
InstallDir "$LOCALAPPDATA\${APP_NAME}"
InstallDirRegKey HKCU "${UNINSTALL_REG_KEY}" "InstallLocation"
RequestExecutionLevel user
; Non-solid LZMA avoids decompressing the entire 33 MB payload before showing the Welcome page,
; which previously kept the Windows wait cursor spinning on startup.
SetCompressor /FINAL lzma
BrandingText "${APP_NAME} ${APP_VERSION} — Windows 11 原生设置增强工具"

; Icons & custom soft-glass UI bitmaps
!define MUI_ICON "..\src-tauri\icons\icon.ico"
!define MUI_UNICON "..\src-tauri\icons\icon.ico"
!define MUI_WELCOMEFINISHPAGE_BITMAP "nsis-welcome.bmp"
!define MUI_UNWELCOMEFINISHPAGE_BITMAP "nsis-welcome.bmp"
!define MUI_HEADERIMAGE
!define MUI_HEADERIMAGE_RIGHT
!define MUI_HEADERIMAGE_BITMAP "nsis-header.bmp"
!define MUI_HEADERIMAGE_UNBITMAP "nsis-header.bmp"
!define MUI_ABORTWARNING
!define MUI_FINISHPAGE_NOAUTOCLOSE
!define MUI_UNFINISHPAGE_NOAUTOCLOSE

; Welcome page copy (Simplified Chinese)
!define MUI_WELCOMEPAGE_TITLE "欢迎安装 ${APP_NAME} ${APP_VERSION}"
!define MUI_WELCOMEPAGE_TEXT "Rudderset 是一款面向 Windows 11 的轻量级原生设置增强工具。$\r$\n$\r$\n• 支持 400 项系统设置（含 312 项原生读写与回滚）$\r$\n• 安全可逆：绝不替换或修改 SystemSettings.exe$\r$\n• 默认安装到当前用户目录，无需管理员权限$\r$\n$\r$\n点击“下一步”继续安装。"

; Finish page: launch Rudderset by default
!define MUI_FINISHPAGE_TITLE "已完成 ${APP_NAME} 安装"
!define MUI_FINISHPAGE_TEXT "${APP_NAME} 已成功安装到您的电脑。您可以随时在应用内管理或一键还原所有设置变更。"
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "立即启动 ${APP_NAME}"

; Installer pages
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

; Uninstaller pages
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; Language
!insertmacro MUI_LANGUAGE "SimpChinese"

Section "Install"
  SetOutPath "$INSTDIR"
  File "Rudderset.exe"
  File /nonfatal "WebView2Loader.dll"
  File /nonfatal "rudderset-server.exe"
  File /nonfatal "README.txt"

  CreateDirectory "$SMPROGRAMS\${APP_NAME}"
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\${APP_EXE}" 0
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\卸载 ${APP_NAME}.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\Uninstall.exe" 0
  CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\${APP_EXE}" 0

  WriteUninstaller "$INSTDIR\Uninstall.exe"

  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "UninstallString" "$\"$INSTDIR\Uninstall.exe$\""
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "DisplayIcon" "$INSTDIR\${APP_EXE},0"
  WriteRegDWORD HKCU "${UNINSTALL_REG_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_REG_KEY}" "NoRepair" 1
SectionEnd

Section "Uninstall"
  Delete "$INSTDIR\Rudderset.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\rudderset-server.exe"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\卸载 ${APP_NAME}.lnk"
  RMDir "$SMPROGRAMS\${APP_NAME}"
  Delete "$DESKTOP\${APP_NAME}.lnk"

  DeleteRegKey HKCU "${UNINSTALL_REG_KEY}"
SectionEnd
