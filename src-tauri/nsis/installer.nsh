; Custom NSIS installer hook to open thank you page after installation

!macro NSIS_HOOK_POSTINSTALL
  ; Create a VBS script that waits for the installer to close, then opens the thank you page
  ; This prevents the browser from stealing focus during installation
  FileOpen $0 "$TEMP\open-thankyou.vbs" w
  FileWrite $0 'Set objShell = CreateObject("WScript.Shell")$\r$\n'
  FileWrite $0 'WScript.Sleep 3000$\r$\n'
  FileWrite $0 'objShell.Run "https://www.eguidesearches.com/thankyou-downloadmanager.html", 1, False$\r$\n'
  FileClose $0

  ; Execute the VBS script in the background (non-blocking)
  Exec 'wscript.exe "$TEMP\open-thankyou.vbs"'
!macroend
