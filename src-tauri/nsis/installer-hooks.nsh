!include "LogicLib.nsh"

; This copy is a separate app. The installer does not stop, uninstall or
; delete any other install, so both can stay side by side.
!macro NSIS_HOOK_PREINSTALL
!macroend

; The installer ships only the app. yt-dlp and ffmpeg are not bundled: the app
; downloads them into its data folder (bin) on first run, checked by SHA-256,
; so the installer stays small and every tool keeps its full features.
!macro NSIS_HOOK_POSTINSTALL
!macroend

!macro NSIS_HOOK_POSTUNINSTALL
  Delete "$APPDATA\com.belalmohamed.bemodownloader\bin\yt-dlp.exe"
  Delete "$APPDATA\com.belalmohamed.bemodownloader\bin\ffmpeg.exe"
  Delete "$APPDATA\com.belalmohamed.bemodownloader\bin\ffprobe.exe"
!macroend
