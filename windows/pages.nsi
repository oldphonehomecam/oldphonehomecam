; The pages of the installer for Windows (installer.nsi): what it says and asks.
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
