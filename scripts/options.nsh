; SPDX-License-Identifier: GPL-3.0-only
; Profile links carry arguments and belong to the user.
; Read the link without resolving it or launching its target. Unknown links
; and shortcuts with arguments are never considered installer-owned.
!macro ShortcutReader PREFIX
Function ${PREFIX}ReadShortcut
  StrCpy $LinkTarget ""
  IfFileExists "$LinkPath" 0 done
  !insertmacro ComHlpr_CreateInProcInstance ${CLSID_ShellLink} ${IID_IShellLink} r0 ""
  ${If} $0 P<> 0
    ${IUnknown::QueryInterface} $0 '("${IID_IPersistFile}",.r1)'
    ${If} $1 P<> 0
      ${IPersistFile::Load} $1 '("$LinkPath",0).r2'
      ${If} $2 == 0
        ${IShellLink::GetArguments} $0 '(.r3,${NSIS_MAX_STRLEN}).r2'
        ${If} $2 == 0
        ${AndIf} $3 == ""
          ${IShellLink::GetPath} $0 '(.r3,${NSIS_MAX_STRLEN},0,0).r2'
          ${If} $2 == 0
            StrCpy $LinkTarget $3
          ${EndIf}
        ${EndIf}
      ${EndIf}
      ${IUnknown::Release} $1 ""
    ${EndIf}
    ${IUnknown::Release} $0 ""
  ${EndIf}
  done:
FunctionEnd
!macroend

!insertmacro ShortcutReader ""
!insertmacro ShortcutReader "un."

!macro RemoveOwnedLink LINK
  StrCpy $LinkPath "${LINK}"
  Call un.ReadShortcut
  ${If} $LinkTarget == "$INSTDIR\${PRODUCT}"
    Delete "$LinkPath"
  ${EndIf}
!macroend

!macro RetirePreviewLink LINK
  StrCpy $LinkPath "${LINK}"
  Call ReadShortcut
  ${If} $LinkTarget == "$PreviousDir\${OLD_PRODUCT}"
    Delete "$LinkPath"
  ${EndIf}
!macroend

Function DetectInstallation
  ReadRegStr $PreviousDir HKCU "${UNINSTALL_KEY}" "InstallLocation"
  ReadRegStr $PreviousVersion HKCU "${UNINSTALL_KEY}" "DisplayVersion"
  ReadRegStr $0 HKCU "${UNINSTALL_KEY}" "UninstallString"
  StrCpy $PreviousProduct "${PRODUCT}"
  StrCpy $PreviousUninstall "${UNINSTALL}"
  ${If} $PreviousDir != ""
  ${AndIf} $0 == '"$PreviousDir\${OLD_UNINSTALL}"'
    StrCpy $PreviousProduct "${OLD_PRODUCT}"
    StrCpy $PreviousUninstall "${OLD_UNINSTALL}"
  ${EndIf}
  ${If} $PreviousDir != ""
  ${AndIf} $0 == '"$PreviousDir\$PreviousUninstall"'
  ${AndIf} ${FileExists} "$PreviousDir\$PreviousUninstall"
    ${If} $INSTDIR == "${DEFAULT_DIR}"
      StrCpy $INSTDIR "$PreviousDir"
    ${EndIf}
    ${VersionCompare} "$PreviousVersion" "${VERSION}" $0
    ${If} $0 == 1
      MessageBox MB_ICONSTOP "$(NewerVersion)" /SD IDOK
      Abort
    ${EndIf}
  ${ElseIf} $PreviousDir != ""
    MessageBox MB_ICONSTOP "$(Occupied)" /SD IDOK
    Abort
  ${Else}
    StrCpy $PreviousDir ""
    StrCpy $PreviousVersion ""
  ${EndIf}

  StrCpy $DesktopChoice ${BST_UNCHECKED}
  StrCpy $StartupChoice ${BST_UNCHECKED}
  StrCpy $LinkPath "${DESKTOP_LINK}"
  Call ReadShortcut
  ReadRegStr $ExistingRun HKCU "${RUN_KEY}" "${RUN_VALUE}"
  ${If} $LinkTarget == "$INSTDIR\${PRODUCT}"
  ${OrIf} $LinkTarget == "$PreviousDir\$PreviousProduct"
    StrCpy $DesktopChoice ${BST_CHECKED}
  ${EndIf}
  ${If} $PreviousProduct == "${OLD_PRODUCT}"
    StrCpy $LinkPath "${OLD_DESKTOP}"
    Call ReadShortcut
    ${If} $LinkTarget == "$PreviousDir\${OLD_PRODUCT}"
      StrCpy $DesktopChoice ${BST_CHECKED}
    ${EndIf}
  ${EndIf}
  ${If} $ExistingRun == '"$INSTDIR\${PRODUCT}" --login'
  ${OrIf} $ExistingRun == '"$PreviousDir\$PreviousProduct" --login'
    StrCpy $StartupChoice ${BST_CHECKED}
  ${EndIf}
  !ifdef TEST_OPTIONS
    StrCpy $DesktopChoice ${BST_CHECKED}
    StrCpy $StartupChoice ${BST_CHECKED}
  !endif
  ClearErrors
FunctionEnd

Function ShowDirectory
  ; Resolve translated text only after Modern UI has selected its language.
  ${If} $PreviousVersion == "${VERSION}"
    SendMessage $mui.DirectoryPage.Text ${WM_SETTEXT} 0 "STR:$(RepairLocation)"
  ${ElseIf} $PreviousDir != ""
    SendMessage $mui.DirectoryPage.Text ${WM_SETTEXT} 0 "STR:$(UpdateLocation)"
  ${EndIf}
FunctionEnd

Function ValidateDirectory
  ; NSIS GetFullPathName returns an empty string for a new folder.
  ; Normalize the path before comparing it with the installed location.
  StrCpy $0 "$INSTDIR"
  StrCmp $0 "" denied
  System::Call 'kernel32::GetFullPathNameW(w r0, i ${NSIS_MAX_STRLEN}, w .r1, p 0) i.r2'
  IntCmp $2 0 denied denied
  IntCmp $2 ${NSIS_MAX_STRLEN} denied 0 denied
  StrCpy $INSTDIR "$1"
  ${GetRoot} "$INSTDIR" $0
  StrCmp "$0" "$INSTDIR" denied
  StrCmp "$0\" "$INSTDIR" denied
  ; A legacy folder must not already contain the new executable names.
  ${If} $INSTDIR == $PreviousDir
  ${AndIf} $PreviousProduct == "${OLD_PRODUCT}"
    IfFileExists "$INSTDIR\${PRODUCT}" denied
    IfFileExists "$INSTDIR\${UNINSTALL}" denied
  ${EndIf}
  ${If} $INSTDIR != $PreviousDir
    ; A new installation always gets its own empty directory.
    FindFirst $2 $3 "$INSTDIR\*.*"
    next_file:
      StrCmp $3 "" all_clear
      StrCmp $3 "." continue_search
      StrCmp $3 ".." continue_search
      FindClose $2
      MessageBox MB_ICONEXCLAMATION "$(Occupied)" /SD IDOK
      Abort
    continue_search:
      FindNext $2 $3
      Goto next_file
    all_clear:
      FindClose $2
    ${If} $PreviousDir != ""
      ; After migration the old marker is only a backup for older versions.
      ${If} ${FileExists} "$PreviousDir\DDCFlow.data\.portable"
        MessageBox MB_ICONEXCLAMATION "$(PortableMove)" /SD IDOK
        Abort
      ${ElseIf} ${FileExists} "$PreviousDir\DDCFlow-Rust.data\.portable"
      ${AndIfNot} ${FileExists} "$PreviousDir\DDCFlow.data\.migrated-v1"
        MessageBox MB_ICONEXCLAMATION "$(PortableMove)" /SD IDOK
        Abort
      ${EndIf}
    ${EndIf}
  ${EndIf}
  ; Avoid overwriting through a redirected application or documentation folder.
  StrCpy $0 "$INSTDIR"
  Call RejectRedirect
  StrCpy $0 "$INSTDIR\licenses"
  Call RejectRedirect

  ; Probe the closest existing parent without creating a directory on Back/Cancel.
  StrCpy $0 "$INSTDIR"
  parent:
    IfFileExists "$0\*.*" probe
    IfFileExists "$0" denied
    ${GetParent} "$0" $1
    StrCmp $1 "" denied
    StrCmp $1 $0 denied
    StrCpy $0 $1
    Goto parent
  probe:
    ClearErrors
    GetTempFileName $1 "$0"
    IfErrors denied
    Delete "$1"
    IfErrors denied
    Return
  denied:
    MessageBox MB_ICONEXCLAMATION "$(NotWritable)" /SD IDOK
    Abort
FunctionEnd

Function RejectRedirect
  System::Call 'kernel32::GetFileAttributesW(w r0) i.r1'
  IntCmp $1 -1 done
  IntOp $1 $1 & 0x400
  IntCmp $1 0 done
  MessageBox MB_ICONSTOP "$(Occupied)" /SD IDOK
  Abort
  done:
FunctionEnd

Function OptionsPage
  !insertmacro MUI_HEADER_TEXT "$(OptionsTitle)" "$(OptionsSubtitle)"
  nsDialogs::Create 1018
  Pop $0
  ${If} $0 == error
    Abort
  ${EndIf}
  ${NSD_CreateCheckBox} 0 3u 100% 14u "$(DesktopOption)"
  Pop $DesktopBox
  ${NSD_SetState} $DesktopBox $DesktopChoice
  ${NSD_CreateLabel} 12u 19u 95% 20u "$(DesktopInfo)"
  Pop $0
  ${NSD_CreateCheckBox} 0 44u 100% 14u "$(StartupOption)"
  Pop $StartupBox
  ${NSD_SetState} $StartupBox $StartupChoice
  ${NSD_CreateLabel} 12u 60u 95% 22u "$(StartupInfo)"
  Pop $0
  ${NSD_CreateHLine} 0 88u 100% 1u ""
  Pop $0
  ${If} $PreviousDir == ""
    StrCpy $1 "$(InstallTarget)"
  ${ElseIf} $PreviousDir != $INSTDIR
    StrCpy $1 "$(MoveTarget)"
  ${ElseIf} $PreviousVersion == "${VERSION}"
    StrCpy $1 "$(RepairTarget)"
  ${Else}
    StrCpy $1 "$(UpdateTarget)"
  ${EndIf}
  ${NSD_CreateLabel} 0 97u 100% 22u "$1"
  Pop $0
  ${NSD_CreateLabel} 0 120u 100% 21u "$INSTDIR"
  Pop $0
  GetFunctionAddress $0 RememberChoices
  nsDialogs::OnBack $0
  nsDialogs::Show
FunctionEnd

Function RememberChoices
  ${NSD_GetState} $DesktopBox $DesktopChoice
  ${NSD_GetState} $StartupBox $StartupChoice
FunctionEnd

Function ReadOptions
  Call RememberChoices
  Call CheckOptions
FunctionEnd

Function CheckOptions
  StrCpy $LinkPath "${START_LINK}"
  Call ReadShortcut
  ${If} ${FileExists} "$LinkPath"
  ${AndIf} $LinkTarget != "$INSTDIR\${PRODUCT}"
  ${AndIf} $LinkTarget != "$PreviousDir\$PreviousProduct"
    MessageBox MB_ICONEXCLAMATION "$(StartConflict)" /SD IDOK
    Abort
  ${EndIf}
  ReadRegStr $ExistingRun HKCU "${RUN_KEY}" "${RUN_VALUE}"
  ${If} $StartupChoice == ${BST_CHECKED}
  ${AndIf} $ExistingRun != ""
  ${AndIf} $ExistingRun != '"$PreviousDir\$PreviousProduct" --login'
  ${AndIf} $ExistingRun != '"$INSTDIR\${PRODUCT}" --login'
    MessageBox MB_ICONEXCLAMATION "$(OptionsFailed)" /SD IDOK
    Abort
  ${EndIf}
  ${If} $DesktopChoice == ${BST_CHECKED}
    StrCpy $LinkPath "${DESKTOP_LINK}"
    Call ReadShortcut
    ${If} ${FileExists} "$LinkPath"
    ${AndIf} $LinkTarget != "$INSTDIR\${PRODUCT}"
    ${AndIf} $LinkTarget != "$PreviousDir\$PreviousProduct"
      MessageBox MB_ICONEXCLAMATION "$(ShortcutConflict)" /SD IDOK
      Abort
    ${EndIf}
  ${EndIf}
FunctionEnd

Function ApplyOptions
  StrCpy $LinkPath "${DESKTOP_LINK}"
  Call ReadShortcut
  ClearErrors
  ${If} $DesktopChoice == ${BST_CHECKED}
    ${IfNot} ${FileExists} "$LinkPath"
    ${OrIf} $LinkTarget == "$PreviousDir\$PreviousProduct"
    ${OrIf} $LinkTarget == "$INSTDIR\${PRODUCT}"
      CreateShortcut "$LinkPath" "$INSTDIR\${PRODUCT}"
    ${Else}
      SetErrors
    ${EndIf}
  ${ElseIf} $LinkTarget == "$PreviousDir\$PreviousProduct"
  ${OrIf} $LinkTarget == "$INSTDIR\${PRODUCT}"
    Delete "$LinkPath"
  ${EndIf}
  IfErrors failed
  ${If} $StartupChoice == ${BST_CHECKED}
    WriteRegStr HKCU "${RUN_KEY}" "${RUN_VALUE}" '"$INSTDIR\${PRODUCT}" --login'
  ${ElseIf} $ExistingRun == '"$PreviousDir\$PreviousProduct" --login'
  ${OrIf} $ExistingRun == '"$INSTDIR\${PRODUCT}" --login'
    DeleteRegValue HKCU "${RUN_KEY}" "${RUN_VALUE}"
  ${EndIf}
  IfErrors failed
  Return
  failed:
    MessageBox MB_ICONEXCLAMATION "$(OptionsFailed)" /SD IDOK
    Abort
FunctionEnd
