; The installer for Windows (bin/package windows). It copies the programs; what takes more than that
; (the service, permissions, the firewall) is `homecamd-service set-up`.
Unicode true
!include MUI2.nsh
!include x64.nsh
!include LogicLib.nsh
!include FileFunc.nsh

!define NAME "Old Phone Home Cam"
!define KEY "Software\Microsoft\Windows\CurrentVersion\Uninstall\OldPhoneHomeCam"
!define PAGE "http://localhost:8766/"

Name "${NAME}"
OutFile "${OUT}"
InstallDir "$PROGRAMFILES64\${NAME}"
RequestExecutionLevel admin
SetCompressor /SOLID lzma
BrandingText "oldphonehomecam.com"
VIProductVersion "${VERSION}.0"
VIAddVersionKey ProductName "${NAME}"
VIAddVersionKey FileDescription "${NAME}, the home computer"
VIAddVersionKey FileVersion "${VERSION}"
VIAddVersionKey LegalCopyright "AGPL-3.0"

Var Video
Var Old

!define MUI_ICON "homecam.ico"
!define MUI_UNICON "homecam.ico"
!define MUI_WELCOMEPAGE_TITLE "Make this computer your home's camera hub"
!define MUI_WELCOMEPAGE_TEXT "It keeps your cameras' video, and any phone at home can watch. Install it on a computer that stays on.$\r$\n$\r$\nIt runs by itself in the background, also when nobody is logged in, and keeps this computer from going to sleep."
!insertmacro MUI_PAGE_WELCOME

!define MUI_PAGE_HEADER_TEXT "Where to keep the video"
!define MUI_PAGE_HEADER_SUBTEXT "About 0.5 to 0.9 GB a day for each camera. The oldest goes first when the disk gets full."
!define MUI_DIRECTORYPAGE_TEXT_TOP "The video goes in a folder of its own, inside the one you choose. A bigger disk is fine if it's always connected."
!define MUI_DIRECTORYPAGE_TEXT_DESTINATION "Inside this folder"
!define MUI_DIRECTORYPAGE_VARIABLE $Video
!define MUI_PAGE_CUSTOMFUNCTION_PRE NewHomeOnly
!insertmacro MUI_PAGE_DIRECTORY
!insertmacro MUI_PAGE_INSTFILES

!define MUI_FINISHPAGE_TITLE "Almost done"
!define MUI_FINISHPAGE_TEXT "Next, give your home a name and an owner password, in your browser on this computer."
!define MUI_FINISHPAGE_RUN
!define MUI_FINISHPAGE_RUN_TEXT "Open it now"
!define MUI_FINISHPAGE_RUN_FUNCTION OpenPage
!insertmacro MUI_PAGE_FINISH

!insertmacro MUI_UNPAGE_CONFIRM
!insertmacro MUI_UNPAGE_INSTFILES
!insertmacro MUI_LANGUAGE "English"

Function .onInit
  ${IfNot} ${RunningX64}
    MessageBox MB_OK|MB_ICONSTOP "${NAME} needs a 64-bit Windows." /SD IDOK
    Abort
  ${EndIf}
  SetRegView 64
  SetShellVarContext all
  StrCpy $Old 0
  IfFileExists "$APPDATA\${NAME}\homecam.env" 0 +2
    StrCpy $Old 1
  ; /VIDEO=<folder> on the command line, for an install without questions (/S)
  ${GetParameters} $0
  ${GetOptions} $0 "/VIDEO=" $Video
  ${If} $Video == ""
    ReadEnvStr $0 SystemDrive
    StrCpy $Video "$0\"
  ${EndIf}
FunctionEnd

; a home that is here already keeps its video where it is
Function NewHomeOnly
  ${If} $Old == 1
    Abort
  ${EndIf}
FunctionEnd

Function OpenPage
  ; as the person, not as the administrator this runs as
  Exec '"$WINDIR\explorer.exe" "${PAGE}"'
FunctionEnd

Section
  SetRegView 64
  SetShellVarContext all
  SetOutPath "$INSTDIR"
  ; an update: the old one lets go of its files
  IfFileExists "$INSTDIR\homecamd-service.exe" 0 +3
    DetailPrint "Stopping the one that's here"
    nsExec::ExecToLog '"$INSTDIR\homecamd-service.exe" take-down'
    Pop $0
  File /r "app\*.*"
  WriteUninstaller "$INSTDIR\uninstall.exe"

  DetailPrint "Setting it up"
  StrCpy $1 $Video 1 -1
  ${If} $1 == "\"
    StrCpy $Video $Video -1
  ${EndIf}
  nsExec::ExecToStack '"$INSTDIR\homecamd-service.exe" set-up "$Video\${NAME}"'
  Pop $0
  Pop $1
  ${If} $0 != 0
    DetailPrint "$1"
    MessageBox MB_OK|MB_ICONSTOP "It couldn't be set up.$\r$\n$\r$\n$1" /SD IDOK
    SetErrorLevel 2
    Abort "$1"
  ${EndIf}

  CreateShortCut "$SMPROGRAMS\${NAME}.lnk" "$WINDIR\explorer.exe" '"${PAGE}"' "$INSTDIR\homecam.ico"
  WriteRegStr HKLM "${KEY}" DisplayName "${NAME}"
  WriteRegStr HKLM "${KEY}" DisplayVersion "${VERSION}"
  WriteRegStr HKLM "${KEY}" Publisher "${NAME}"
  WriteRegStr HKLM "${KEY}" DisplayIcon "$INSTDIR\homecam.ico"
  WriteRegStr HKLM "${KEY}" URLInfoAbout "https://oldphonehomecam.com"
  WriteRegStr HKLM "${KEY}" UninstallString '"$INSTDIR\uninstall.exe"'
  WriteRegStr HKLM "${KEY}" QuietUninstallString '"$INSTDIR\uninstall.exe" /S'
  WriteRegDWORD HKLM "${KEY}" NoModify 1
  WriteRegDWORD HKLM "${KEY}" NoRepair 1
SectionEnd

Section Uninstall
  SetRegView 64
  SetShellVarContext all
  nsExec::ExecToLog '"$INSTDIR\homecamd-service.exe" take-down'
  Pop $0
  ; only what the installer put there
  !include "files.nsh"
  Delete "$INSTDIR\uninstall.exe"
  RMDir "$INSTDIR"
  Delete "$SMPROGRAMS\${NAME}.lnk"
  DeleteRegKey HKLM "${KEY}"
  MessageBox MB_OK "${NAME} is gone. Your video and settings are still on this computer. To delete them too, delete the folder $APPDATA\${NAME} and the one with your video." /SD IDOK
SectionEnd
