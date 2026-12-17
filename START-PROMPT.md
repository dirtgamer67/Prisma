Wir bauen "Prisma": ein eigenes Dock für Windows 11, das später die Taskleiste ersetzt.
Ich lerne gerade programmieren. Erkläre mir bei jedem Schritt kurz auf Deutsch, was du tust und warum.
Der komplette Projektplan steht in PLAN.md in diesem Ordner. Lies ihn zuerst.

TECHNIK
- Tauri 2, Rust-Kern mit der Crate `windows` (windows-rs), Oberfläche in Svelte + TypeScript.
- Glas-Effekt: Acrylic über die Crate `window-vibrancy`, Feinheiten mit CSS.
- Einstellungen als JSON in %APPDATA%\prisma.

HEUTE NUR ETAPPE 0 UND 1
Etappe 0 – Setup:
- Projekt in diesem Ordner anlegen, Git initialisieren, sinnvolle .gitignore.
- CLAUDE.md anlegen mit: Projektziel, Ordnerstruktur, Befehle zum Starten/Bauen/Testen, Code-Regeln.

Etappe 1 – Grund-Dock:
- Rahmenloses, transparentes Fenster, immer im Vordergrund, unten mittig, nicht in der Taskleiste und nicht in Alt+Tab.
- Angepinnte Apps aus der Einstellungsdatei (Name, Pfad zur .exe). Icons aus der .exe auslesen.
- Laufende Apps erkennen (sichtbare Hauptfenster) und mit Punkt unter dem Icon markieren. Geschlossene Apps verlieren den Punkt sofort.
- Klick: App starten, oder wenn sie läuft, ihr Fenster in den Vordergrund holen; nochmal klicken minimiert.
- Rechtsklick: "Anheften"/"Lösen", "Beenden".
- Hover-Vergrößerung wie bei macOS, weich animiert.
- Rechts im Dock: Uhrzeit und Datum.
- Die Windows-Taskleiste bleibt in dieser Etappe noch sichtbar. Nichts an Windows-Einstellungen ändern.

QUALITÄT
- Im Leerlauf unter 1 % CPU und unter 150 MB RAM. Keine Dauerschleifen, sondern Windows-Ereignisse nutzen (z. B. SetWinEventHook).
- Fehler nie verschlucken: in eine Log-Datei in %APPDATA%\prisma\logs schreiben.
- Kleine, verständliche Module statt einer Riesendatei.

VORGEHEN
1. Zeig mir zuerst einen kurzen Plan mit Ordnerstruktur und den Schritten. Warte auf mein OK.
2. Baue dann Schritt für Schritt. Nach jedem funktionierenden Teil: kurz testen, Git-Commit mit klarer Nachricht.
3. Am Ende: Sag mir, wie ich es starte, was fertig ist und was in Etappe 2 kommt.
