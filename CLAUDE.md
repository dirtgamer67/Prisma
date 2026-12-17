# Prisma

Eigenes Glas-Dock für Windows 11, das später die Taskleiste ersetzt.
Der vollständige Plan mit allen Etappen steht in [PLAN.md](PLAN.md).

Der Entwickler lernt gerade programmieren: Erkläre jeden Schritt kurz auf Deutsch (was und warum).

## Aktueller Stand

- Etappe 0 (Setup) und Etappe 1 (Grund-Dock) sind in Arbeit.
- Die Windows-Taskleiste bleibt bis Etappe 2 sichtbar. **Keine Windows-Einstellungen ändern.**
- Erst zur nächsten Etappe, wenn die aktuelle stabil läuft und committet ist.

## Technik

- **Tauri 2**: Rust-Kern + Web-Oberfläche in einem schlanken Fenster (WebView2).
- **Rust-Crate `windows`** (windows-rs) für Win32-Aufrufe (Fenster, Icons, Ereignisse).
- **SvelteKit (SPA-Modus) + TypeScript** für die Oberfläche.
- **Glas**: Acrylic über `window-vibrancy`, Feinheiten mit CSS.
- **Einstellungen**: `%APPDATA%\prisma\settings.json`
- **Logs**: `%APPDATA%\prisma\logs\prisma.log`

## Ordnerstruktur

```
src/                         Oberfläche (Svelte + TypeScript)
  routes/+page.svelte        Einstiegsseite = das Dock
  lib/api.ts                 Brücke zu Rust (invoke + Events)
  lib/types.ts               Datentypen, die Rust und Oberfläche teilen
  lib/magnify.ts             Rechnung für die Hover-Vergrößerung (reine Funktion, getestet)
  lib/components/            Dock, DockIcon, ContextMenu, Clock
  lib/styles/glass.css       Glas-Optik
src-tauri/                   Rust-Kern
  src/main.rs                nur der Startpunkt
  src/lib.rs                 Tauri-Setup, steckt die Module zusammen
  src/logging.rs             Log-Datei schreiben
  src/settings.rs            Einstellungen laden/speichern
  src/dock_window.rs         Fenster-Stil, Position, Acrylic
  src/icons.rs               Icon aus einer .exe lesen
  src/window_tracker.rs      laufende Apps über SetWinEventHook verfolgen
  src/app_actions.rs         starten, fokussieren, minimieren, beenden
  src/commands.rs            Befehle, die die Oberfläche aufrufen darf
  tauri.conf.json            Fenster- und Build-Einstellungen
  capabilities/              Rechte der Oberfläche
```

## Befehle

| Zweck | Befehl |
| --- | --- |
| Abhängigkeiten installieren | `npm install` |
| Dock im Entwicklungsmodus starten | `npm run tauri dev` |
| Fertige .exe + Installer bauen | `npm run tauri build` |
| TypeScript/Svelte prüfen | `npm run check` |
| Tests der Oberfläche | `npm test` |
| Tests des Rust-Kerns | `cargo test --manifest-path src-tauri/Cargo.toml` |
| Rust-Linter | `cargo clippy --manifest-path src-tauri/Cargo.toml -- -D warnings` |

Voraussetzungen: Node.js, Rust (stable-msvc), Visual Studio Build Tools mit „Desktopentwicklung mit C++“, WebView2.

## Code-Regeln

- **Kleine Module** mit einer Aufgabe; keine Datei über ~300 Zeilen.
- **Fehler nie verschlucken**: in Rust `Result` zurückgeben und mit `log::error!` ins Log schreiben; kein `unwrap()` außer in Tests. In TypeScript Fehler von `invoke` abfangen und an Rust melden (`log_frontend`).
- **Keine Dauerschleifen / kein Polling**: Windows-Ereignisse nutzen (z. B. `SetWinEventHook`). Ziel im Leerlauf: unter 1 % CPU, unter 150 MB RAM.
- **`unsafe`** nur in den Windows-Modulen, kurz halten und mit einem `// SAFETY:`-Kommentar begründen.
- **Reine Logik testen** (Einstellungen, Vergrößerung, Fenster-Filter) mit Unit-Tests.
- Variablen und Funktionen auf Englisch, Kommentare und Commit-Nachrichten auf Deutsch.
- Keine Telemetrie, keine Netzwerkzugriffe ohne klaren Grund.
- Nach jedem funktionierenden Teil: testen, dann Git-Commit mit klarer Nachricht.
