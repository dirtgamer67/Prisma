# Baut das verschickbare Prisma-Paket: release\Prisma-Paket\ und release\Prisma-Paket.zip
# Inhalt: Prisma-Installer, Jarvis (ohne private Dateien), Browser-Erweiterung (Firefox + Chrome/Edge), Einrichtungs-Skript.
# Aufruf im Prisma-Ordner:  powershell -ExecutionPolicy Bypass -File scripts\make-package.ps1
$ErrorActionPreference = "Stop"
$root = Split-Path $PSScriptRoot -Parent
$ziel = Join-Path $root "release\Prisma-Paket"
$jarvis = Join-Path ([Environment]::GetFolderPath("MyDocuments")) "Jarvis"

Write-Host "1/4 Prisma-Installer bauen …"
Push-Location $root
npm run tauri build -- --bundles nsis
if ($LASTEXITCODE -ne 0) { throw "Build fehlgeschlagen" }
Pop-Location
$setup = Get-ChildItem (Join-Path $root "src-tauri\target\release\bundle\nsis") -Filter "*-setup.exe" | Sort-Object LastWriteTime | Select-Object -Last 1

Write-Host "2/4 Paket-Ordner anlegen …"
if (Test-Path $ziel) { Remove-Item $ziel -Recurse -Force }
New-Item -ItemType Directory $ziel | Out-Null
Copy-Item $setup.FullName (Join-Path $ziel $setup.Name)
Copy-Item (Join-Path $root "packaging\Installieren.bat"), (Join-Path $root "packaging\installieren.ps1"), (Join-Path $root "packaging\LIES MICH.txt") $ziel

Write-Host "3/4 Jarvis und Browser-Erweiterungen kopieren (ohne private Dateien) …"
if (Test-Path (Join-Path $jarvis "jarvis.py")) {
    # Nicht mit: Einstellungen, Protokoll, Zwischenspeicher – die entstehen auf jedem PC neu.
    robocopy $jarvis (Join-Path $ziel "Jarvis") /E /NFL /NDL /NJH /NJS /NP `
        /XD __pycache__ stimm_cache .git `
        /XF jarvis_konfig.json jarvis.log "*.log" "*.pyc" "*.db" "*.sqlite" ".env" | Out-Null
    if ($LASTEXITCODE -ge 8) { throw "Jarvis kopieren fehlgeschlagen" }
} else {
    Write-Warning "Jarvis nicht gefunden ($jarvis) – Paket ohne Jarvis."
}
$ext = Join-Path $ziel "Firefox-Erweiterung"
robocopy (Join-Path $root "extension\firefox") $ext /E /NFL /NDL /NJH /NJS /NP | Out-Null
Get-ChildItem (Join-Path $root "extension\dist") -Filter "*.xpi" -ErrorAction SilentlyContinue |
    Sort-Object LastWriteTime | Select-Object -Last 1 | Copy-Item -Destination $ext
node (Join-Path $root "scripts\build-chromium.mjs")
if ($LASTEXITCODE -ne 0) { throw "Chrome-/Edge-Erweiterung bauen fehlgeschlagen" }
robocopy (Join-Path $root "extension\dist\chromium") (Join-Path $ziel "Chrome-Edge-Erweiterung") /E /NFL /NDL /NJH /NJS /NP | Out-Null

Write-Host "4/4 ZIP packen …"
$zip = Join-Path $root "release\Prisma-Paket.zip"
if (Test-Path $zip) { Remove-Item $zip -Force }
Compress-Archive -Path $ziel -DestinationPath $zip
"Fertig: $zip ({0:N0} MB)" -f ((Get-Item $zip).Length / 1MB)
