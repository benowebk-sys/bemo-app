!include "LogicLib.nsh"

; This copy is a separate app. The installer does not stop, uninstall or
; delete any other install, so both can stay side by side.
!macro NSIS_HOOK_PREINSTALL
!macroend

; The app looks for yt-dlp and ffmpeg in its data folder (bin). The installer
; ships them in $INSTDIR\bin; after the copy they are moved into the data folder
; so the app finds them on first run and the install folder stays small.
!macro BEMO_MOVE_TOOL NAME
  IfFileExists "$INSTDIR\bin\${NAME}" 0 +4
  CopyFiles /SILENT "$INSTDIR\bin\${NAME}" "$APPDATA\com.belalmohamed.bemodownloader\bin\${NAME}"
  IfFileExists "$APPDATA\com.belalmohamed.bemodownloader\bin\${NAME}" 0 +2
  Delete "$INSTDIR\bin\${NAME}"
!macroend

!macro NSIS_HOOK_POSTINSTALL
  CreateDirectory "$APPDATA\com.belalmohamed.bemodownloader\bin"
  !insertmacro BEMO_MOVE_TOOL "yt-dlp.exe"
  !insertmacro BEMO_MOVE_TOOL "ffmpeg.exe"
  !insertmacro BEMO_MOVE_TOOL "ffprobe.exe"
  RMDir "$INSTDIR\bin"
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  Delete "$APPDATA\com.belalmohamed.bemodownloader\bin\yt-dlp.exe"
  Delete "$APPDATA\com.belalmohamed.bemodownloader\bin\ffmpeg.exe"
  Delete "$APPDATA\com.belalmohamed.bemodownloader\bin\ffprobe.exe"
!macroend
