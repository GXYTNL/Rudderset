; Rudderset Modern UI 2 Installer (cross-built on Linux)
; MIT OR Apache-2.0

Unicode True
XPStyle on
ManifestDPIAware true
ManifestSupportedOS all

!include "MUI2.nsh"

!define APP_NAME "Rudderset"
!define APP_VERSION "0.1.8"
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
; Windows File Properties -> Details
VIProductVersion "${APP_VERSION}.0"
VIFileVersion "${APP_VERSION}.0"
VIAddVersionKey /LANG=2052 "ProductName" "${APP_NAME}"
VIAddVersionKey /LANG=2052 "ProductVersion" "${APP_VERSION}"
VIAddVersionKey /LANG=2052 "FileDescription" "Rudderset - Windows 11 设置增强工具"
VIAddVersionKey /LANG=2052 "FileVersion" "${APP_VERSION}.0"
VIAddVersionKey /LANG=2052 "InternalName" "Rudderset-Setup"
VIAddVersionKey /LANG=2052 "OriginalFilename" "Rudderset-Setup-${APP_VERSION}.exe"
VIAddVersionKey /LANG=2052 "CompanyName" "${APP_PUBLISHER}"
VIAddVersionKey /LANG=2052 "LegalCopyright" "Copyright (c) 2026 GXYTNL (MIT OR Apache-2.0)"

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

; Components page copy (Simplified Chinese)
!define MUI_COMPONENTSPAGE_TEXT_TOP "请选择需要安装的组件与系统快捷方式选项（快捷方式默认已勾选，可按需取消）："
!define MUI_COMPONENTSPAGE_TEXT_COMPLIST "选择安装选项："

; Finish page: launch Rudderset by default
!define MUI_FINISHPAGE_TITLE "已完成 ${APP_NAME} 安装"
!define MUI_FINISHPAGE_TEXT "${APP_NAME} 已成功安装到您的电脑。$\r$\n$\r$\n点击“完成”关闭安装向导。"
!define MUI_FINISHPAGE_RUN "$INSTDIR\${APP_EXE}"
!define MUI_FINISHPAGE_RUN_TEXT "立即启动 ${APP_NAME}"

; Installer pages
!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_COMPONENTS
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

; Uninstaller pages
!define MUI_UNCONFIRMPAGE_TEXT_TOP "卸载将删除 ${APP_NAME} 程序文件，并同时清除本软件保存的设置、缓存、历史与快照、注册表项、快捷方式、开机启动项和 rudderset:// 协议。$\r$\n$\r$\n通过 ${APP_NAME} 修改过的 Windows 系统设置会保持现状；若曾用 ${APP_NAME} 开启“永久暂停更新”，卸载时会尽量恢复原值（可能弹出管理员授权）。"
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES

; Language
!insertmacro MUI_LANGUAGE "SimpChinese"

Section "Rudderset 主程序（必选）" SecCore
  SectionIn RO
  SetOutPath "$INSTDIR"
  File "Rudderset.exe"
  File /nonfatal "WebView2Loader.dll"
  File /nonfatal "README.txt"

  ; Remove the dev server left behind by 0.1.3 installs so an upgrade does not keep mixed files.
  Delete "$INSTDIR\rudderset-server.exe"

  WriteUninstaller "$INSTDIR\Uninstall.exe"

  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "DisplayVersion" "${APP_VERSION}"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "Publisher" "${APP_PUBLISHER}"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "UninstallString" "$\"$INSTDIR\Uninstall.exe$\""
  WriteRegStr HKCU "${UNINSTALL_REG_KEY}" "DisplayIcon" "$INSTDIR\${APP_EXE},0"
  WriteRegDWORD HKCU "${UNINSTALL_REG_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_REG_KEY}" "NoRepair" 1

  ; In-place upgrade: keep existing protocol / autostart registrations working by
  ; pointing them at this install location. Never creates them if absent.
  ReadRegStr $0 HKCU "Software\Classes\rudderset\shell\open\command" ""
  StrCmp $0 "" +2 0
    WriteRegStr HKCU "Software\Classes\rudderset\shell\open\command" "" "$\"$INSTDIR\${APP_EXE}$\" $\"%1$\""
  ReadRegStr $1 HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "NewSettings"
  StrCmp $1 "" +2 0
    WriteRegStr HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "NewSettings" "$\"$INSTDIR\${APP_EXE}$\" --minimized"
SectionEnd

Function .onInit
  ; Close a running Rudderset so an upgrade can overwrite Rudderset.exe.
  nsExec::ExecToStack 'taskkill /IM ${APP_EXE} /F'
  Pop $0
  Pop $1
  Sleep 600
FunctionEnd

Section "创建桌面快捷方式" SecDesktop
  SetOutPath "$INSTDIR"
  CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\${APP_EXE}" 0 "" "" "Rudderset ${APP_VERSION} - Windows 11 Settings"
SectionEnd

Section "创建开始菜单快捷方式" SecStartMenu
  SetOutPath "$INSTDIR"
  CreateDirectory "$SMPROGRAMS\${APP_NAME}"
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${APP_EXE}" "" "$INSTDIR\${APP_EXE}" 0 "" "" "Rudderset ${APP_VERSION} - Windows 11 Settings"
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\卸载 ${APP_NAME}.lnk" "$INSTDIR\Uninstall.exe" "" "$INSTDIR\Uninstall.exe" 0
SectionEnd

!insertmacro MUI_FUNCTION_DESCRIPTION_BEGIN
  !insertmacro MUI_DESCRIPTION_TEXT ${SecCore} "安装 Rudderset 桌面主程序与卸载程序（必需组件，不可取消）。"
  !insertmacro MUI_DESCRIPTION_TEXT ${SecDesktop} "在当前用户桌面创建 Rudderset 快捷方式图标（默认勾选）。"
  !insertmacro MUI_DESCRIPTION_TEXT ${SecStartMenu} "在 Windows 开始菜单中创建 Rudderset 程序组及卸载快捷方式（默认勾选）。"
!insertmacro MUI_FUNCTION_DESCRIPTION_END

Section "Uninstall"
  ; Stop the running app (and its WebView2 children release data files afterwards).
  nsExec::ExecToStack 'taskkill /IM ${APP_EXE} /F'
  Pop $0
  Pop $1
  Sleep 800

  ; Ask Rudderset itself to remove everything it created: HKCU\Software\Rudderset,
  ; HKCU\Software\NewSettings, HKCU\Software\Classes\rudderset, Run\NewSettings,
  ; shortcuts, %APPDATA%\dev.gxyt.rudderset, %LOCALAPPDATA%\dev.gxyt.rudderset and the
  ; owned Windows Update permanent-pause overlay. Log: %TEMP%\rudderset-uninstall-cleanup.log
  IfFileExists "$INSTDIR\${APP_EXE}" 0 fallback_cleanup
    ExecWait '"$INSTDIR\${APP_EXE}" --uninstall-cleanup' $2
    Goto cleanup_done
  fallback_cleanup:
    ; Rudderset.exe missing: still clear the per-user registry and data folders.
    DeleteRegKey HKCU "Software\Rudderset"
    DeleteRegKey HKCU "Software\NewSettings"
    DeleteRegKey HKCU "Software\Classes\rudderset"
    DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "NewSettings"
    RMDir /r "$APPDATA\dev.gxyt.rudderset"
    RMDir /r "$LOCALAPPDATA\dev.gxyt.rudderset"
    Delete "$APPDATA\Microsoft\Windows\Start Menu\Programs\${APP_NAME}.lnk"
  cleanup_done:

  Delete "$INSTDIR\Rudderset.exe"
  Delete "$INSTDIR\WebView2Loader.dll"
  Delete "$INSTDIR\README.txt"
  Delete "$INSTDIR\rudderset-server.exe"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir /r "$INSTDIR"

  Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\卸载 ${APP_NAME}.lnk"
  RMDir /r "$SMPROGRAMS\${APP_NAME}"
  Delete "$DESKTOP\${APP_NAME}.lnk"
  Delete "$APPDATA\Microsoft\Windows\Start Menu\Programs\${APP_NAME}.lnk"

  DeleteRegKey HKCU "${UNINSTALL_REG_KEY}"
  ; Belt and braces in case the helper could not run.
  DeleteRegKey HKCU "Software\Rudderset"
  DeleteRegKey HKCU "Software\NewSettings"
  DeleteRegKey HKCU "Software\Classes\rudderset"
  DeleteRegValue HKCU "Software\Microsoft\Windows\CurrentVersion\Run" "NewSettings"
SectionEnd
