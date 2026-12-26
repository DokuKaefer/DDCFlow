; SPDX-License-Identifier: GPL-3.0-only
Unicode true
RequestExecutionLevel user
ManifestDPIAware true
!include "MUI2.nsh"
!include "x64.nsh"
!include "LogicLib.nsh"
!include "nsDialogs.nsh"
!include "FileFunc.nsh"
!include "WordFunc.nsh"
!include "Win\COM.nsh"
!include "build.nsh"
Name "DDCFlow"
OutFile "candidate.exe"
BrandingText "DDCFlow ${VERSION}"
; Keep the entire data stream inspectable without running an installer.
SetCompressor zlib
SetCompress off
SetDateSave off
SetDatablockOptimize off
CRCCheck force
!define PRODUCT "DDCFlow.exe"
!define OLD_PRODUCT "DDCFlow-Rust.exe"
!define OLD_UNINSTALL "Uninstall-DDCFlow-Rust.exe"
!define UNINSTALL "Uninstall-DDCFlow.exe"
!define RUN_VALUE "DDCFlow-RustPreview"
!ifdef TEST_SETUP
  !define TEST_ROOT "$TEMP\DDCFlow-Setup-${TEST_SETUP}"
  !define UNINSTALL_KEY "Software\DDCFlow-Rust-Test-${TEST_SETUP}\Install"
  !define RUN_KEY "Software\DDCFlow-Rust-Test-${TEST_SETUP}\Options"
  !define DESKTOP_LINK "${TEST_ROOT}\Desktop.lnk"
  !define START_LINK "${TEST_ROOT}\Start.lnk"
  !define OLD_START "${TEST_ROOT}\PreviousStart.lnk"
  !define OLD_DESKTOP "${TEST_ROOT}\PreviousDesktop.lnk"
  !define DEFAULT_DIR "${TEST_ROOT}\Programs\DDCFlow"
!else
  !define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\DDCFlow-RustPreview"
  !define RUN_KEY "Software\Microsoft\Windows\CurrentVersion\Run"
  !define DESKTOP_LINK "$DESKTOP\DDCFlow.lnk"
  !define START_LINK "$SMPROGRAMS\DDCFlow.lnk"
  !define OLD_START "$SMPROGRAMS\DDCFlow Rust.lnk"
  !define OLD_DESKTOP "$DESKTOP\DDCFlow Rust.lnk"
  !define DEFAULT_DIR "$LOCALAPPDATA\Programs\DDCFlow"
  !define MUI_FINISHPAGE_RUN "$INSTDIR\${PRODUCT}"
!endif
InstallDir "${DEFAULT_DIR}"
!define MUI_ICON "app.ico"
!define MUI_UNICON "app.ico"
VIProductVersion "${VERSION}.0"
VIAddVersionKey "ProductName" "DDCFlow"
VIAddVersionKey "FileDescription" "DDCFlow Setup"
VIAddVersionKey "FileVersion" "${VERSION}"
VIAddVersionKey "LegalCopyright" "DokuKaefer"
!define MUI_ABORTWARNING
!define MUI_ABORTWARNING_TEXT "$(CancelSetup)"
Var PreviousDir
Var PreviousProduct
Var PreviousUninstall
Var PreviousVersion
Var DesktopChoice
Var StartupChoice
Var DesktopBox
Var StartupBox
Var LinkPath
Var LinkTarget
Var ExistingRun
!define MUI_WELCOMEPAGE_TITLE "$(WelcomeTitle)"
!define MUI_WELCOMEPAGE_TEXT "$(WelcomeInfo)"
!insertmacro MUI_PAGE_WELCOME
!define MUI_PAGE_HEADER_SUBTEXT "$(DirectorySubtitle)"
!define MUI_DIRECTORYPAGE_TEXT_TOP "$(NewLocation)"
!define MUI_PAGE_CUSTOMFUNCTION_SHOW ShowDirectory
!define MUI_PAGE_CUSTOMFUNCTION_LEAVE ValidateDirectory
!insertmacro MUI_PAGE_DIRECTORY
Page custom OptionsPage ReadOptions
!define MUI_PAGE_HEADER_SUBTEXT "$(InstallingInfo)"
!insertmacro MUI_PAGE_INSTFILES
!define MUI_FINISHPAGE_TITLE "$(FinishTitle)"
!define MUI_FINISHPAGE_TEXT "$(FinishInfo)"
!insertmacro MUI_PAGE_FINISH
!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "German"
!insertmacro MUI_LANGUAGE "English"
!insertmacro MUI_LANGUAGE "French"
!insertmacro MUI_LANGUAGE "Spanish"
!include "translations.nsh"
!include "options.nsh"

Function .onInit
  SetShellVarContext current
  ${IfNot} ${RunningX64}
    MessageBox MB_ICONSTOP "$(Platform)" /SD IDOK
    Abort
  ${EndIf}
  SetRegView 64
  !ifdef TEST_LANG
    StrCpy $LANGUAGE ${TEST_LANG}
  !endif
  Call DetectInstallation
FunctionEnd

Function un.onInit
  SetShellVarContext current
  SetRegView 64
  ReadRegStr $0 HKCU "${UNINSTALL_KEY}" "InstallLocation"
  ReadRegStr $1 HKCU "${UNINSTALL_KEY}" "UninstallString"
  ${If} $0 != $INSTDIR
  ${OrIf} $1 != '"$INSTDIR\${UNINSTALL}"'
    Abort
  ${EndIf}
FunctionEnd

!macro CheckRunning DIR EXE
  IfFileExists "${DIR}\${EXE}" 0 unlocked
  retry:
  ClearErrors
  FileOpen $0 "${DIR}\${EXE}" a
  IfErrors locked
  FileClose $0
  Goto unlocked
  locked:
    MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(CloseApp)" /SD IDCANCEL IDRETRY retry
    Abort
  unlocked:
!macroend

; The bootstrap process may still hold its image when the temporary
; uninstaller starts. Retry only our explicit list of installed files.
!macro DeleteInstalledFile PATH
  StrCpy $4 80
  ${Do}
    ClearErrors
    Delete "${PATH}"
    ${IfNot} ${FileExists} "${PATH}"
      ClearErrors
      ${ExitDo}
    ${EndIf}
    IntOp $4 $4 - 1
    ${If} $4 <= 0
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "$(CloseApp)" /SD IDCANCEL IDRETRY +2
      Abort
      StrCpy $4 80
    ${EndIf}
    Sleep 100
  ${Loop}
!macroend

Section
  Call ValidateDirectory
  Call CheckOptions
  ${If} $PreviousDir != ""
    !insertmacro CheckRunning "$PreviousDir" "$PreviousProduct"
  ${EndIf}
  ClearErrors
  SetOutPath "$INSTDIR"
  IfErrors failed
  !insertmacro InstallFiles
  WriteUninstaller "$INSTDIR\${UNINSTALL}"
  IfErrors failed
  CreateShortcut "${START_LINK}" "$INSTDIR\${PRODUCT}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "DDCFlow"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\${PRODUCT}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\${UNINSTALL}"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  IfErrors failed
  Call ApplyOptions
  ; Retire only the registered preview's own files after a successful update.
  ${If} $PreviousProduct == "${OLD_PRODUCT}"
    !insertmacro RetirePreviewLink "${OLD_START}"
    !insertmacro RetirePreviewLink "${OLD_DESKTOP}"
  ${EndIf}
  ${If} $PreviousDir != ""
  ${AndIf} $PreviousDir != $INSTDIR
    !insertmacro RemoveFiles "$PreviousDir" "$PreviousProduct" "$PreviousUninstall"
  ${ElseIf} $PreviousProduct == "${OLD_PRODUCT}"
    !insertmacro DeleteInstalledFile "$PreviousDir\$PreviousProduct"
    !insertmacro DeleteInstalledFile "$PreviousDir\$PreviousUninstall"
  ${EndIf}
  Goto done
  failed:
    MessageBox MB_ICONSTOP "$(InstallFailed)" /SD IDOK
    Abort
  done:
SectionEnd

Section "Uninstall"
  !insertmacro CheckRunning "$INSTDIR" "${PRODUCT}"
  !insertmacro RemoveOwnedLink "${DESKTOP_LINK}"
  !insertmacro RemoveOwnedLink "${START_LINK}"
  ReadRegStr $0 HKCU "${RUN_KEY}" "${RUN_VALUE}"
  ${If} $0 == '"$INSTDIR\${PRODUCT}" --login'
    DeleteRegValue HKCU "${RUN_KEY}" "${RUN_VALUE}"
  ${EndIf}
  SetOutPath "$TEMP"
  !insertmacro RemoveFiles "$INSTDIR" "${PRODUCT}" "${UNINSTALL}"
  DeleteRegKey HKCU "${UNINSTALL_KEY}"
SectionEnd
