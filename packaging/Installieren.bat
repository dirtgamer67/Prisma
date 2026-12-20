@echo off
rem Startet die Einrichtung von Prisma (siehe installieren.ps1)
powershell -NoProfile -ExecutionPolicy Bypass -File "%~dp0installieren.ps1"
if errorlevel 1 pause
