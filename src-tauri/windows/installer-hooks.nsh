; Installer-Hooks für Prisma (eingebunden über bundle.windows.nsis.installerHooks in tauri.conf.json).
;
; Läuft Prisma noch, kann der Installer prisma.exe nicht überschreiben
; („Error opening file for writing … prisma.exe“). Deshalb vor dem Kopieren beenden:
; zuerst nur das eigentliche Prisma – sein Wächter (prisma.exe --guard) holt dabei die
; Windows-Taskleiste zurück und beendet sich selbst –, danach was aus diesem Ordner noch übrig ist.
; Betrifft nur prisma.exe aus dem Installationsordner, keine anderen Programme.

!macro PRISMA_STOP_RUNNING
  DetailPrint "Laufendes Prisma beenden …"
  nsExec::Exec `powershell -NoProfile -ExecutionPolicy Bypass -Command "$$d = '$INSTDIR'; $$all = Get-CimInstance Win32_Process -Filter 'Name=''prisma.exe''' | Where-Object { $$_.ExecutablePath -and $$_.ExecutablePath.StartsWith($$d, 'OrdinalIgnoreCase') }; $$all | Where-Object { $$_.CommandLine -notmatch '--guard' } | ForEach-Object { Stop-Process -Id $$_.ProcessId -Force -ErrorAction SilentlyContinue }; Start-Sleep -Seconds 3; Get-Process prisma -ErrorAction SilentlyContinue | Where-Object { $$_.Path -and $$_.Path.StartsWith($$d, 'OrdinalIgnoreCase') } | Stop-Process -Force -ErrorAction SilentlyContinue; Start-Sleep -Milliseconds 500"`
  Pop $0
!macroend

!macro NSIS_HOOK_PREINSTALL
  !insertmacro PRISMA_STOP_RUNNING
!macroend

!macro NSIS_HOOK_PREUNINSTALL
  !insertmacro PRISMA_STOP_RUNNING
!macroend
