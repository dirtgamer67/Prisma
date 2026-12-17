# Prisma

Eigenes Glas-Dock für Windows 11, das später die Taskleiste ersetzt.
Der vollständige Plan mit allen Etappen steht in [PLAN.md](PLAN.md).

Der Entwickler lernt gerade programmieren: Erkläre jeden Schritt kurz auf Deutsch (was und warum).

## Aktueller Stand

- Etappe 0 (Setup) und Etappe 1 (Grund-Dock) sind fertig. Nächstes Ziel: Etappe 2 (Taskleiste ersetzen).
- Die Windows-Taskleiste bleibt bis Etappe 2 sichtbar. **Keine Windows-Einstellungen ändern.**
- Erst zur nächsten Etappe, wenn die aktuelle stabil läuft und committet ist.

## Bekannte Grenzen (Etappe 1)

- Store-Apps (z. B. WhatsApp, Rechner): Icon fehlt (steckt im App-Paket, nicht in der .exe) → Platzhalter-Buchstabe. Anheften startet sie nicht zuverlässig (bräuchten ihre App-ID).
- Minimierte Store-Apps können als `ApplicationFrameHost.exe` erscheinen.
- Dock nur auf dem Hauptbildschirm; Bildschirmwechsel/Auflösungsänderung erst nach Neustart.
- Kontextmenü ist ein normales Windows-Menü (Glas-Menü kommt mit Etappe 6).

## Aufbau des Docks

- Zwei Fenster: `main` (durchsichtige WebView mit Icons, Fensterregion = nur der Balken klickbar, beim Hovern das ganze Fenster) und `glass` (ohne Inhalt, Acrylic, liegt genau hinter dem Balken).
- Beide sind Werkzeugfenster (`WS_EX_TOOLWINDOW` + `WS_EX_NOACTIVATE`): nicht in Taskleiste/Alt+Tab, nehmen keinen Fokus.
- Die Oberfläche meldet die Balkenposition per `set_dock_layout`; Rust setzt Region und Glas-Position.
- Laufende Apps: Thread `window-tracker` mit `SetWinEventHook`, 40-ms-Entprellung, Ereignis `running-apps-changed`.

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
  lib/dockItems.ts           angepinnte + laufende Apps zu Dock-Einträgen zusammenführen
  lib/contextMenu.ts         Rechtsklick-Menü (natives Windows-Menü)
  lib/components/            Dock, DockIcon, Clock
  lib/styles/glass.css       Glas-Optik
src-tauri/                   Rust-Kern
  src/main.rs                nur der Startpunkt
  src/lib.rs                 Tauri-Setup, steckt die Module zusammen
  src/logging.rs             Log-Datei schreiben
  src/paths.rs               Speicherorte, Pfadvergleich
  src/state.rs               gemeinsamer Zustand
  src/win32.rs               kleine Win32-Helfer (Fenster auflisten, Prozesspfad)
  src/window_filter.rs       Regeln: welches Fenster ist eine "App"? (getestet)
  src/app_info.rs            Anzeigename aus der .exe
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
| CPU/RAM im Leerlauf messen | `powershell -ExecutionPolicy Bypass -File scripts\measure-idle.ps1` |

Voraussetzungen: Node.js, Rust (stable-msvc), Visual Studio Build Tools mit „Desktopentwicklung mit C++“, WebView2.

## Code-Regeln

- **Kleine Module** mit einer Aufgabe; keine Datei über ~300 Zeilen.
- **Fehler nie verschlucken**: in Rust `Result` zurückgeben und mit `log::error!` ins Log schreiben; kein `unwrap()` außer in Tests. In TypeScript Fehler von `invoke` abfangen und mit `reportError` (src/lib/api.ts) ins Log schreiben.
- **Keine Dauerschleifen / kein Polling**: Windows-Ereignisse nutzen (z. B. `SetWinEventHook`). Ziel im Leerlauf: unter 1 % CPU, unter 150 MB RAM.
- **`unsafe`** nur in den Windows-Modulen, kurz halten und mit einem `// SAFETY:`-Kommentar begründen.
- **Reine Logik testen** (Einstellungen, Vergrößerung, Fenster-Filter) mit Unit-Tests.
- Variablen und Funktionen auf Englisch, Kommentare und Commit-Nachrichten auf Deutsch.
- Keine Telemetrie, keine Netzwerkzugriffe ohne klaren Grund.
- Nach jedem funktionierenden Teil: testen, dann Git-Commit mit klarer Nachricht.
