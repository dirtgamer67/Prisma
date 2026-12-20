@echo off
rem Startet die Einrichtung von Prisma (siehe installieren.ps1)
if not exist "%~dp0installieren.ps1" (
  echo Bitte die ZIP zuerst entpacken: Rechtsklick auf die ZIP - "Alle extrahieren"
  echo und dann Installieren.bat im entpackten Ordner starten.
  pause
  exit /b 1
)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0installieren.ps1"
if errorlevel 1 pause
