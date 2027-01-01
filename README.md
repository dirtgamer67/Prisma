# Prisma

Ein Glas-Dock für Windows 11, das die Taskleiste ersetzt. Gebaut mit Tauri 2 (Rust) und Svelte.

## Was es kann

- **Dock:** angeheftete und laufende Apps, Live-Vorschau der Fenster, Tray-Symbole, Uhr, ein Dock pro Bildschirm
- **Startmenü und Schnellsuche:** Apps, Dateien, Rechner, Einheiten, Websuche
- **Kontrollzentrum:** Lautstärke gesamt und pro App, WLAN, Bluetooth, Kalender, Timer
- **Musik:** Widget, Mini-Player und Songtexte; auf Wunsch das Musikvideo hinter den Desktop-Symbolen
- **Aussehen:** Farben, Unschärfe, Ecken und Glas-Effekte sind einstellbar
- **Spielmodus:** Bei Vollbild-Programmen verschwindet das Dock

Was noch kommt, steht in [PLAN.md](PLAN.md).

## Installieren

1. Unter [Releases](https://github.com/dirtgamer67/Prisma/releases/latest) die ZIP laden und entpacken.
2. `Prisma-Setup.exe` starten.

Prisma ist nicht signiert, deshalb warnt Windows: „Weitere Informationen“, dann „Trotzdem ausführen“.
Mehr dazu steht in der `LIES MICH.txt` in der ZIP.

> **Code und Download sind nicht gleich alt.** Der Download v2 enthält Prisma 0.2.3. Der Code in diesem Repo ist
> Version 0.1.0. Wer selbst baut, bekommt also die ältere Fassung.

Deinstallieren: Windows-Einstellungen, Apps, Prisma.

## Bedienen

| Was | Wie |
|---|---|
| Windows-Taskleiste sofort zurückholen | **Strg + Alt + Umschalt + T** |
| Schnellsuche | **Alt + Leertaste** oder die Lupe |
| Startmenü | Start-Knopf im Dock |
| Kontrollzentrum | Klick auf das Netz- oder Lautsprecher-Symbol, Mausrad ändert die Lautstärke |
| Kalender | Klick auf die Uhr |
| Mini-Player | Klick auf den Titel im Musik-Widget |
| Einstellungen | Startmenü, Zahnrad |

Beim Beenden von Prisma kommt die Windows-Taskleiste von selbst zurück. „Echtes Glas“ ist von Haus aus an; Prisma
fehlt dann auf Screenshots und Aufnahmen.

## Browser-Erweiterung

Spotify, Apple Music und andere Programme erkennt Prisma ohne Zusatz. Für YouTube Music im Browser gibt es eine
Erweiterung für Firefox, Chrome, Edge, Opera und Brave. Sie bringt Warteschlange, genaue Songtexte und Spulen.
Anleitung: [extension/firefox/README.md](extension/firefox/README.md).

## Sprachassistent Jarvis

Prisma kann Jarvis als Kugel im Dock zeigen. Jarvis ist ein eigenes Programm und **nicht** in diesem Repo. Die Kugel
erscheint nur, wenn `Dokumente\Jarvis\jarvis.py` vorhanden ist.

## Was ins Internet geht

- Titel und Interpret gehen für den Songtext an lrclib.net. Abschaltbar unter Einstellungen, Musik.
- Musikvideos kommen von YouTube und werden über YouTube Music gesucht.
- Die Websuche öffnet Google, aber nur, wenn du sie auswählst.

Prisma sendet keine Telemetrie.

## Selbst bauen

Gebraucht werden Windows 11, Node.js 22, Rust (stable-msvc), die Visual Studio Build Tools mit „Desktopentwicklung mit
C++“ und WebView2.

```powershell
npm install
npm run tauri dev
```

| Zweck | Befehl |
|---|---|
| Installer bauen | `npm run tauri build` |
| Oberfläche prüfen | `npm run check` |
| Oberfläche testen | `npm test` |
| Rust-Kern testen | `cargo test --manifest-path src-tauri/Cargo.toml` |
| Erweiterung für Chrome und Edge bauen | `npm run build-chromium` |

## Was wo liegt

| Ordner | Inhalt |
|---|---|
| `src/` | Oberfläche (Svelte, TypeScript) |
| `src-tauri/` | Rust-Kern |
| `extension/` | Browser-Erweiterung |
| `packaging/`, `scripts/` | Paket zum Weitergeben |

Aufbau, Code-Regeln und bekannte Grenzen stehen in [CLAUDE.md](CLAUDE.md).

Einstellungen liegen in `%APPDATA%\prisma\settings.json`, Protokolle in `%APPDATA%\prisma\logs`.

## Lizenz

Inhaber sind [schlagii](https://github.com/slogic3d-cloud) und [dirtgamer67](https://github.com/dirtgamer67). Nur sie dürfen
die Software verkaufen, verändern, weiterentwickeln und weitergeben. Andere dürfen sie unverändert privat benutzen.
Genau steht es in [LICENSE](LICENSE).
