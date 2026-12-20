# Prisma – Einrichtung für einen neuen PC (liegt im verschickten Paket, gestartet über „Installieren.bat“).
# Schritte: 1. Prisma installieren  2. auf Wunsch Jarvis (Python, Pakete, Ollama + Gratis-Gehirn)  3. Prisma starten.
# Installiert wird nur aus offiziellen Quellen (Prisma-Installer aus diesem Ordner, Python und Ollama über winget).
$ErrorActionPreference = "Stop"
$paket = $PSScriptRoot
$dokumente = [Environment]::GetFolderPath("MyDocuments")
$jarvisZiel = Join-Path $dokumente "Jarvis"
$modell = "qwen3:8b"

function Schritt($text) { Write-Host ""; Write-Host "== $text ==" -ForegroundColor Cyan }
function Frage($text) { (Read-Host "$text (j/n)").Trim().ToLower() -in @("j", "ja", "y", "yes") }
function Ok($text) { Write-Host "   $text" -ForegroundColor Green }
function Hinweis($text) { Write-Host "   $text" -ForegroundColor Yellow }

function Python-Finden {
    # Echtes Python 3.12/3.13 (nicht der Platzhalter aus dem Microsoft Store)
    foreach ($v in @("3.13", "3.12")) {
        try { $p = (& py "-$v" -c "import sys; print(sys.executable)" 2>$null); if ($LASTEXITCODE -eq 0 -and $p) { return $p.Trim() } } catch {}
    }
    $basis = Join-Path $env:LOCALAPPDATA "Programs\Python"
    if (Test-Path $basis) {
        $exe = Get-ChildItem $basis -Directory | Sort-Object Name -Descending | ForEach-Object { Join-Path $_.FullName "python.exe" } | Where-Object { Test-Path $_ } | Select-Object -First 1
        if ($exe) { return $exe }
    }
    return $null
}

function Winget-Installieren($id, $name) {
    if (-not (Get-Command winget -ErrorAction SilentlyContinue)) {
        throw "winget fehlt (App-Installer aus dem Microsoft Store). Bitte $name selbst installieren und das Skript neu starten."
    }
    Write-Host "   Installiere $name (offizielle winget-Quelle) …"
    winget install --id $id -e --silent --scope user --accept-package-agreements --accept-source-agreements
    if ($LASTEXITCODE -ne 0 -and $LASTEXITCODE -ne -1978335189) { throw "$name konnte nicht installiert werden (Code $LASTEXITCODE)." }  # -1978335189 = schon installiert
}

# Protokoll auf dem Desktop – bei Problemen diese Datei schicken.
$protokoll = Join-Path ([Environment]::GetFolderPath("Desktop")) "Prisma-Installation.txt"
try { Start-Transcript -Path $protokoll -Force | Out-Null } catch {}
trap {
    Write-Host ""
    Write-Host "FEHLER: $_" -ForegroundColor Red
    Write-Host "Das Protokoll liegt auf dem Desktop: Prisma-Installation.txt" -ForegroundColor Yellow
    try { Stop-Transcript | Out-Null } catch {}
    exit 1
}

# Direkt aus der ZIP gestartet? Dann hat Windows nur dieses Skript ausgepackt, der Rest fehlt.
if ($paket -match '\\Temp\\|\\Temporary Internet Files\\' -and -not (Test-Path (Join-Path $paket "Jarvis"))) {
    throw "Bitte die ZIP zuerst entpacken (Rechtsklick auf die ZIP → 'Alle extrahieren') und dann Installieren.bat im entpackten Ordner starten."
}
# Aus dem Internet geladene Dateien sind markiert – sonst blockiert Windows Installer und Skripte.
Get-ChildItem $paket -Recurse -File | Unblock-File -ErrorAction SilentlyContinue

Write-Host "Prisma – Glas-Dock für Windows 11" -ForegroundColor White
Write-Host "Dieses Skript installiert Prisma und auf Wunsch den Sprachassistenten Jarvis."

# ---------------------------------------------------------------- 1. Prisma
Schritt "1. Prisma installieren"
$setup = Get-ChildItem $paket -Filter "Prisma*setup*.exe" | Select-Object -First 1
if (-not $setup) { throw "Prisma-Installer fehlt im Paket." }
$lauf = Start-Process $setup.FullName -ArgumentList "/S" -Wait -PassThru
if ($lauf.ExitCode -ne 0) {
    throw "Der Prisma-Installer brach ab (Code $($lauf.ExitCode)). Hat Windows ihn blockiert (SmartScreen / intelligente App-Steuerung)? Dann $($setup.Name) einmal per Doppelklick starten: 'Weitere Informationen' → 'Trotzdem ausführen'."
}
$prisma = @("$env:LOCALAPPDATA\Prisma\prisma.exe", "$env:ProgramFiles\Prisma\prisma.exe") | Where-Object { Test-Path $_ } | Select-Object -First 1
if ($prisma) { Ok "Prisma installiert: $prisma" } else { Hinweis "Prisma-Installer ist fertig, prisma.exe aber nicht am Standard-Ort gefunden." }

# ---------------------------------------------------------------- 2. Jarvis
Schritt "2. Sprachassistent Jarvis (optional)"
Write-Host "   Jarvis hört auf 'Jarvis', beantwortet Fragen und bedient Programme. Er denkt gratis auf diesem PC"
Write-Host "   (braucht eine Grafikkarte mit ~8 GB, lädt einmalig ca. 6 GB) – oder mit einem eigenen Claude-Schlüssel."
if (Frage "   Jarvis mit einrichten?") {
    # Python
    $python = Python-Finden
    if (-not $python) {
        Winget-Installieren "Python.Python.3.12" "Python 3.12"
        $python = Python-Finden
        if (-not $python) { throw "Python wurde installiert, aber nicht gefunden. Bitte den PC neu starten und das Skript noch einmal ausführen." }
    }
    Ok "Python: $python"

    # Jarvis-Dateien nach Dokumente\Jarvis (eigene Einstellungen bleiben bei einem Update erhalten)
    robocopy (Join-Path $paket "Jarvis") $jarvisZiel /E /NFL /NDL /NJH /NJS /NP /XF jarvis_konfig.json | Out-Null
    if ($LASTEXITCODE -ge 8) { throw "Jarvis konnte nicht nach $jarvisZiel kopiert werden." }
    Ok "Jarvis liegt in $jarvisZiel"

    Write-Host "   Installiere Jarvis' Python-Pakete (dauert ein paar Minuten) …"
    & $python -m pip install --disable-pip-version-check -q -r (Join-Path $jarvisZiel "requirements.txt")
    if ($LASTEXITCODE -ne 0) { throw "Die Python-Pakete für Jarvis konnten nicht installiert werden." }
    Ok "Pakete installiert"

    # Ollama + Gratis-Gehirn
    $ollama = (Get-Command ollama -ErrorAction SilentlyContinue).Source
    if (-not $ollama) { $ollama = "$env:LOCALAPPDATA\Programs\Ollama\ollama.exe" }
    if (-not (Test-Path $ollama)) {
        Winget-Installieren "Ollama.Ollama" "Ollama (Gratis-Gehirn)"
        $ollama = "$env:LOCALAPPDATA\Programs\Ollama\ollama.exe"
    }
    if (Test-Path $ollama) {
        Write-Host "   Lade Jarvis' Gratis-Gehirn ($modell, ca. 5 GB) …"
        try { Invoke-WebRequest -UseBasicParsing "http://127.0.0.1:11434/api/version" -TimeoutSec 2 | Out-Null }
        catch { Start-Process $ollama -ArgumentList "serve" -WindowStyle Hidden; Start-Sleep -Seconds 4 }
        & $ollama pull $modell
        if ($LASTEXITCODE -eq 0) { Ok "Gratis-Gehirn bereit" } else { Hinweis "Download klappte nicht – Jarvis versucht es beim ersten Start selbst." }
    } else {
        Hinweis "Ollama nicht gefunden – Jarvis braucht dann einen Claude-Schlüssel (Prisma › Einstellungen › Dock)."
    }
} else {
    Hinweis "Ohne Jarvis – die Kugel im Dock erscheint dann nicht. Später einfach dieses Skript noch einmal starten."
}

# ---------------------------------------------------------------- 3. Firefox
Schritt "3. Musik aus YouTube Music (optional)"
$xpi = Get-ChildItem (Join-Path $paket "Firefox-Erweiterung") -Filter "*.xpi" -ErrorAction SilentlyContinue | Select-Object -First 1
if ($xpi) {
    Write-Host "   Für genaue Songtexte und Musikvideos mit YT Music: die Datei"
    Write-Host "   $($xpi.FullName)"
    Write-Host "   auf ein Firefox-Fenster ziehen und 'Hinzufügen' klicken."
} else {
    Write-Host "   Firefox: Anleitung in Firefox-Erweiterung\README.md"
}
Write-Host "   Chrome, Edge, Opera, Brave: Erweiterungen-Seite öffnen (z. B. chrome://extensions),"
Write-Host "   'Entwicklermodus' an, 'Entpackte Erweiterung laden' → Ordner"
Write-Host "   $(Join-Path $paket 'Chrome-Edge-Erweiterung')"
Write-Host "   (Ordner danach nicht löschen – der Browser lädt sie bei jedem Start von dort.)"

# ---------------------------------------------------------------- 4. Start
Schritt "Fertig"
Write-Host "   Prisma ersetzt die Taskleiste. Notfall-Taste: Strg+Alt+Umschalt+T holt die Windows-Taskleiste zurück."
if ($prisma -and (Frage "   Prisma jetzt starten?")) { Start-Process $prisma }
Write-Host ""
try { Stop-Transcript | Out-Null } catch {}
Read-Host "Enter zum Schließen"
