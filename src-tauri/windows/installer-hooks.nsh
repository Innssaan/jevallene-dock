; "Failed to kill Jevallene": Tauri's own check (Restart Manager on jevallene.exe) aborts when one copy will not shut down. Jevallene runs
; helpers under the same name (the taskbar guardian, the Win-key hook), and they exit right as Jevallene quits, so the
; check raced their exit. Close Jevallene gracefully first (it restores the taskbar on WM_CLOSE, invariant 2), then wait
; up to 10 s for every jevallene.exe to be gone before that check runs.
!macro WAIT_FOR_JEVALLENE_EXIT
  StrCpy $R7 0
  ${Do}
    ; find exits 0 while a jevallene.exe is listed.
    nsExec::Exec 'cmd /c tasklist /FI "IMAGENAME eq ${MAINBINARYNAME}.exe" /NH | find /I "${MAINBINARYNAME}.exe"'
    Pop $R6
    ${If} $R6 != 0
      ${Break}
    ${EndIf}
    ${If} $R7 = 0
      nsExec::Exec 'taskkill /IM "${MAINBINARYNAME}.exe"'
      Pop $R6
    ${EndIf}
    Sleep 500
    IntOp $R7 $R7 + 1
  ${LoopUntil} $R7 >= 20
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro WAIT_FOR_JEVALLENE_EXIT
!macroend
