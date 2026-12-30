; Amer per-user Windows installer (NSIS 3.x / MUI2), adapted from VODKA's scripts/vodka-setup.nsi.
; Built by .github/workflows/build-release.yml with:
;   /DVERSION=x.y.z /DPAYLOAD=<staged-amer-win64-dir> /DICON=<icon.ico> /DOUTFILE=<Amer-Setup.exe>
;   /DUNINSTALL_FILES=<generated list of the payload files>
;
; Installs into %LOCALAPPDATA%\Amer (no admin / UAC required) so the
; launcher's built-in self-updater can update "Amer.exe" and vodka.exe in place.

Unicode True

!include "MUI2.nsh"
!include "LogicLib.nsh"
!include "nsDialogs.nsh"

!ifndef VERSION
  !error "VERSION must be defined (/DVERSION=x.y.z)"
!endif
!ifndef PAYLOAD
  !error "PAYLOAD must be defined (/DPAYLOAD=path)"
!endif
!ifndef ICON
  !error "ICON must be defined (/DICON=path)"
!endif
!ifndef OUTFILE
  !error "OUTFILE must be defined (/DOUTFILE=path)"
!endif

!define APP_NAME "Amer"
!define PUBLISHER "ZuanCrisp"
!define LAUNCHER "Amer.exe"
!define UNINSTALL_KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\${APP_NAME}"
!define APP_KEY "Software\${APP_NAME}"

Name "${APP_NAME} ${VERSION}"
OutFile "${OUTFILE}"
InstallDir "$LOCALAPPDATA\${APP_NAME}"
InstallDirRegKey HKCU "${APP_KEY}" "InstallDir"
RequestExecutionLevel user
SetCompressor /SOLID lzma
ShowInstDetails show
ShowUnInstDetails show

; Modern UI configuration
!define MUI_ABORTWARNING
!define MUI_ICON "${ICON}"
!define MUI_UNICON "${ICON}"
!define MUI_WELCOMEPAGE_TITLE "Install ${APP_NAME} ${VERSION}"
!define MUI_WELCOMEPAGE_TEXT "This wizard installs ${APP_NAME} and its launcher into your user folder (no administrator rights needed).$\r$\n$\r$\nAfter installation, launch ${APP_NAME} from your Desktop or Start Menu shortcut to set up your files and start playing."
!define MUI_FINISHPAGE_RUN "$INSTDIR\${LAUNCHER}"
!define MUI_FINISHPAGE_RUN_TEXT "Launch ${APP_NAME}"
!define MUI_FINISHPAGE_NOAUTOCLOSE

!insertmacro MUI_PAGE_WELCOME
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES
!insertmacro MUI_PAGE_FINISH

UninstPage custom un.SavesPage un.SavesLeave
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_UNPAGE_FINISH

!insertmacro MUI_LANGUAGE "English"

Section "Install" SecInstall
  SetOutPath "$INSTDIR"

  ; Copy only the release payload; never delete user-downloaded runtimes
  ; (dlss, fsr, streamline, D3D12, xess, mfg, mods, bindings.ini) on upgrade.
  File /r /x config.json "${PAYLOAD}\*.*"

  ; rpc\config.json holds the player's Rich Presence settings: install it once, never overwrite it.
  SetOutPath "$INSTDIR\rpc"
  SetOverwrite off
  File "${PAYLOAD}\rpc\config.json"
  SetOverwrite on
  SetOutPath "$INSTDIR"

  ; Save install dir for future upgrades
  WriteRegStr HKCU "${APP_KEY}" "InstallDir" "$INSTDIR"

  ; Write uninstaller and HKCU Add/Remove Programs metadata
  WriteUninstaller "$INSTDIR\Uninstall.exe"

  ; Size of the files this installer ships, in KB. Measuring $INSTDIR instead
  ; would walk every runtime, mod and cache the user keeps there, which takes
  ; minutes on an upgrade and delays the shortcuts and registry entries below.
  SectionGetSize ${SecInstall} $0

  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayName" "${APP_NAME}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayVersion" "${VERSION}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "Publisher" "${PUBLISHER}"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "DisplayIcon" "$INSTDIR\${LAUNCHER},0"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "InstallLocation" "$INSTDIR"
  WriteRegStr HKCU "${UNINSTALL_KEY}" "UninstallString" '"$INSTDIR\Uninstall.exe"'
  WriteRegStr HKCU "${UNINSTALL_KEY}" "QuietUninstallString" '"$INSTDIR\Uninstall.exe" /S'
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoModify" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "NoRepair" 1
  WriteRegDWORD HKCU "${UNINSTALL_KEY}" "EstimatedSize" $0

  ; Start Menu and Desktop shortcuts (WorkingDirectory = $INSTDIR)
  CreateDirectory "$SMPROGRAMS\${APP_NAME}"
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk" "$INSTDIR\${LAUNCHER}" "" "$INSTDIR\${LAUNCHER}" 0
  CreateShortCut "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk" "$INSTDIR\Uninstall.exe"
  CreateShortCut "$DESKTOP\${APP_NAME}.lnk" "$INSTDIR\${LAUNCHER}" "" "$INSTDIR\${LAUNCHER}" 0
SectionEnd

; ---- uninstalling: nothing of Amer stays on the PC, but for a copy of the saves in Downloads if that is wanted ----
; The launcher does the work (amer/home.rs): it knows its folders, gives the game's folder its own files back, and is tested.

Var Keep ; "saves" or "all"
Var KeepBox

Function un.onInit
  StrCpy $Keep "saves" ; also for /S
FunctionEnd

Function un.SavesPage
  !insertmacro MUI_HEADER_TEXT "Uninstall ${APP_NAME}" "Everything of ${APP_NAME} is removed from this PC."
  nsDialogs::Create 1018
  Pop $0
  ${NSD_CreateLabel} 0 0 100% 40u "This removes the launcher, its settings, saves, shaders, logs, mods and shortcuts.$\r$\n$\r$\nYour game folder is not touched."
  Pop $0
  ${NSD_CreateCheckbox} 0 50u 100% 12u "Keep a copy of my saves in Downloads (recommended)"
  Pop $KeepBox
  ${NSD_CreateLabel} 0 74u 100% 24u "If you also use Vodka Continued's own launcher from a ZIP: both may share one folder in AppData, with its saves. Then keep the copy."
  Pop $0
  ${If} $Keep == "saves"
    ${NSD_Check} $KeepBox
  ${EndIf}
  nsDialogs::Show
FunctionEnd

Function un.SavesLeave
  ${NSD_GetState} $KeepBox $0
  ${If} $0 == ${BST_CHECKED}
    StrCpy $Keep "saves"
  ${Else}
    StrCpy $Keep "all"
    MessageBox MB_YESNO|MB_ICONEXCLAMATION|MB_DEFBUTTON2 "Delete your saves too, without a copy?" IDYES +2
    Abort
  ${EndIf}
FunctionEnd

Section "Uninstall"
  SetOutPath "$TEMP" ; a folder in use cannot be removed
  ${If} ${FileExists} "$INSTDIR\${LAUNCHER}"
    again:
    DetailPrint "Removing settings, shaders, logs and mods..."
    ExecWait '"$INSTDIR\${LAUNCHER}" --amer-uninstall $Keep' $0
    ${If} $0 == 3
      MessageBox MB_RETRYCANCEL|MB_ICONEXCLAMATION "${APP_NAME} or the game is still running. Close it, then choose Retry." /SD IDCANCEL IDRETRY again
      SetErrorLevel 3
      Abort "${APP_NAME} is still running. Nothing was removed."
    ${ElseIf} $0 == 2
      MessageBox MB_OK|MB_ICONSTOP "Your saves could not be copied to Downloads, so nothing was removed." /SD IDOK
      SetErrorLevel 2
      Abort "The saves could not be copied. Nothing was removed."
    ${EndIf}
  ${EndIf}

  ; Shortcuts
  Delete "$DESKTOP\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\${APP_NAME}.lnk"
  Delete "$SMPROGRAMS\${APP_NAME}\Uninstall ${APP_NAME}.lnk"
  RMDir "$SMPROGRAMS\${APP_NAME}"

  ; The files of the release, all but the launcher
  !include "${UNINSTALL_FILES}"

  ; What is left is not ours: only gone when the player says so. (The launcher lists nothing where the game itself is.)
  ${If} ${FileExists} "$INSTDIR\${LAUNCHER}"
    ExecWait '"$INSTDIR\${LAUNCHER}" --amer-uninstall rest' $0
    ${If} $0 == 5
      MessageBox MB_YESNO|MB_ICONQUESTION|MB_DEFBUTTON2 "$INSTDIR$\r$\n$\r$\nstill has files that ${APP_NAME} did not make. Delete them too?" /SD IDNO IDNO +2
      ExecWait '"$INSTDIR\${LAUNCHER}" --amer-uninstall rest-delete' $0
    ${EndIf}
  ${EndIf}
  Delete "$INSTDIR\${LAUNCHER}"
  Delete "$INSTDIR\Uninstall.exe"
  RMDir "$INSTDIR"

  DeleteRegKey HKCU "${UNINSTALL_KEY}"
  DeleteRegKey HKCU "${APP_KEY}"
SectionEnd
