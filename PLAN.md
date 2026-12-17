# Projektplan: Prisma – eigenes Glas-Dock für Windows

Stand: 17.12.2026 · Die bearbeitbare Version mit Diagrammen liegt in Claude: https://claude.ai/artifact/SGWYFbx4L9mpASVeVYLWYx

## Ziel

Ein eigenes Dock für Windows 11, das die Taskleiste ersetzt, nach Glas aussieht und Glass Dock dort schlägt, wo es schwächelt.

| Bereich | Glass Dock 2.0.1 | Ziel für Prisma |
| --- | --- | --- |
| Musikvideo-Start | bis etwa 30 s | unter 3 s |
| Video-Sync | teils mehrere Sekunden daneben | unter 0,1 s Abweichung |
| Quellcode | geschlossen | eigener, auf GitHub |
| Mehrere Monitore | Dock nur auf einem Bildschirm | Dock auf jedem Monitor |
| Tray-Apps | kein Rechtsklick-Menü | echtes Kontextmenü der App |
| Absturz | – | Wächterprozess holt die Taskleiste sofort zurück |

## Architektur

- **Quellen:** Firefox-Erweiterung (exakte Position aus YT Music, per WebSocket nur lokal), Windows-Schnittstellen (Fenster, Apps, Medien/SMTC, Audio, WLAN, Bluetooth), Internet-Dienste (YouTube-IFrame-Player, lrclib.net).
- **Rust-Kern (Tauri):** Sync-Regler, App- und Fenster-Tracker, Einstellungen, Logs, lokaler WebSocket-Server.
- **Oberflächen:** Dock-Fenster (eins pro Monitor), Kontrollzentrum mit Musik-Widget, Video-Hintergrund hinter den Desktop-Icons.
- **Wächterprozess:** überwacht den Kern und holt bei Absturz die Windows-Taskleiste zurück.

## Technik-Stack

| Teil | Technik |
| --- | --- |
| App-Rahmen | Tauri 2 |
| Windows-Zugriff | Rust-Crate `windows` (windows-rs) |
| Oberfläche | Svelte + TypeScript + CSS |
| Glas, Stufe 1 | Acrylic (Crate `window-vibrancy`) + CSS |
| Glas, Stufe 2 | WebGL-Shader über ein Bild des Desktops (Windows Graphics Capture) |
| Musik-Infos | Windows-Medienschnittstelle (SMTC) |
| YT Music exakt | eigene Firefox-Erweiterung + lokaler WebSocket |
| Musikvideo | Fenster hinter den Desktop-Icons + offizieller YouTube-IFrame-Player |
| Songtexte | lrclib.net |
| Einstellungen | JSON in %APPDATA%\prisma |
| Veröffentlichung | GitHub Actions + Tauri-Updater mit signierten Updates |

## Roadmap

| Etappe | Inhalt | Dauer (grob) | Meilenstein |
| --- | --- | --- | --- |
| 0 · Setup | Tauri-Projekt, Git, CLAUDE.md | 1 Tag | |
| 1 · Grund-Dock | Apps, Klicks, Hover, Acrylic-Glas | 2–3 Tage | nutzbares Dock |
| 2 · Taskleiste weg | Wächter, Notfall-Taste, Vorschau, Spielmodus | 3–5 Tage | ersetzt die Taskleiste |
| 3 · Musik | Widget, Firefox-Erweiterung, Songtexte | 3–4 Tage | |
| 4 · Musikvideo | präziser Sync, Vorladen, Hotkeys | 3–5 Tage | Ziel: unter 3 s, unter 0,1 s |
| 5 · Kontrollzentrum | Tray, App-Menü, Schnellsuche | ca. 1 Woche | |
| 6 · Liquid Glass | Shader, Animationen, Themes, Visualizer | ca. 1 Woche | |
| 7 · Extras | Profile, Monitore, Installer, Updater | fortlaufend | |

Erst zur nächsten Etappe, wenn die aktuelle stabil läuft und committet ist.

## Musikvideo-Sync

1. **Position messen:** Die Firefox-Erweiterung liest auf music.youtube.com aus dem `<video>`-Element `currentTime`, `paused` und `playbackRate`, 4-mal pro Sekunde und bei Play, Pause oder Spulen sofort, mit Zeitstempel.
2. **Übertragen:** per WebSocket an `127.0.0.1`. Das Dock rechnet zwischen zwei Meldungen mit der Uhr weiter.
3. **Video finden ohne Suche:** Die passende Musikvideo-ID steht bei vielen Songs schon in den Seitendaten von YT Music (Song/Video-Umschalter). Nur wenn sie fehlt, wird auf YouTube gesucht und das Ergebnis gemerkt.
4. **Vorladen:** Ein zweiter, unsichtbarer Player lädt das Video des nächsten Songs vor.
5. **Nachregeln:** unter 0,08 s nichts tun, bis 2 s über das Tempo (0,95 bis 1,05) angleichen, darüber springen.
6. **Feinjustieren:** Hotkeys verschieben das Video in 0,25-s-Schritten, gespeichert pro Video.
7. **Andere Player:** Spotify und Co. über die Windows-Medienschnittstelle.

Videos, die das Einbetten verbieten, werden übersprungen (animiertes Cover statt Video). Der Ton des Videos bleibt stumm.

## Eigene Feature-Ideen

| Feature | Was es macht | Aufwand | Etappe |
| --- | --- | --- | --- |
| Spielmodus | Bei Vollbild-Spielen verschwindet das Dock, Effekte und Video pausieren | klein | 2 |
| Pro-App-Lautstärke | Discord, Spiel und Musik einzeln regeln | mittel | 5 |
| Profile | Gaming, Schule, Programmieren mit eigenen Apps und Optik | mittel | 7 |
| Farbe aus dem Cover | Akzente passend zum Albumcover oder Video | klein | 3 |
| Visualizer | Dock-Rand pulsiert zum Ton | mittel | 6 |
| Schnellsuche | Apps, Dateien, Rechner, Einheiten, Websuche | mittel | 5 |
| Ablage-Stapel | Downloads als aufklappbarer Fächer | klein | 7 |
| Zwischenablage-Verlauf | Letzte Kopien mit einem Klick einfügen | klein | 7 |
| Hardware-Widget | CPU, GPU, RAM live | mittel | 7 |
| Lokale Schnittstelle | Andere Programme (z. B. Jarvis) steuern Prisma | mittel | 7 |
| Themes | Farben, Formen, Glas-Stärke als teilbare Datei | klein | 6 |
| Mehrere Monitore | Dock pro Bildschirm, Video auf wählbarem Monitor | mittel | 7 |

## Qualitätsziele

| Ziel | Messlatte |
| --- | --- |
| RAM im Leerlauf | unter 150 MB |
| CPU im Leerlauf | unter 1 % |
| Animationen | flüssig in der Bildwiederholrate des Monitors |
| Start bis Dock sichtbar | unter 1 s |
| Musikvideo nach Songwechsel | unter 3 s |
| Video-Abweichung | unter 0,1 s |

- **Wächterprozess**, **Notfall-Taste**, **saubere Deinstallation**, **keine Telemetrie**, **automatische Tests** für Sync-Logik und Einstellungen.

## Risiken

| Risiko | Gegenmittel |
| --- | --- |
| Taskleiste ausblenden kann dich ohne Taskleiste zurücklassen | Wächterprozess und Notfall-Taste ab Etappe 2 |
| Windows-Updates ändern den Trick für das Fenster hinter den Icons | Fallback: Video als normales Fenster ganz unten |
| Manche YouTube-Videos verbieten Einbetten | nächster Treffer oder animiertes Cover |
| Fremde Tray-Icons auslesen ist knifflig | spät einplanen, notfalls Windows-Infobereich einblenden |
| Liquid-Glass-Shader kann viel GPU kosten | nur bei Bewegung neu zeichnen, im Spielmodus aus |
| Ohne Zertifikat warnt Windows beim Installieren | für dich egal, vor Veröffentlichung entscheiden |

Eigener Name, eigene Icons, eigenes Design: Glass Dock nur als Inspiration.
