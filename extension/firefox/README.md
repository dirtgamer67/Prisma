# Prisma – YT-Music-Brücke (Firefox, Chrome, Edge, Opera, Brave)

Meldet Titel, Interpret und die **genaue Position** von YouTube Music an das Prisma-Dock.
Damit laufen Fortschrittsbalken und Songtext exakt mit – und später (Etappe 4) das Musikvideo.

- Verbindet sich nur mit `ws://127.0.0.1:47813` (dein eigener PC).
- Läuft nur auf `music.youtube.com`. Für den Songtext fragt sie bei jedem neuen Lied
  YT Music selbst (genau wie der Reiter „Songtext“) – keine anderen Seiten, keine Daten an Dritte.
- Die Knöpfe im Dock (Play/Pause, Weiter, Zurück) steuern dann YT Music direkt.

## Einbauen (zum Ausprobieren)

1. In Firefox `about:debugging#/runtime/this-firefox` öffnen.
2. **Temporäres Add-on laden …** klicken.
3. Die Datei `extension/firefox/manifest.json` aus diesem Ordner auswählen.
4. YT Music öffnen (oder neu laden) und ein Lied starten.

**Nach einem Update** der Erweiterung: in `about:debugging` bei „Prisma – YT-Music-Brücke“
auf **Neu laden** klicken und den YT-Music-Tab neu laden.

Temporäre Add-ons verschwinden, wenn Firefox neu startet – dann Schritt 1–3 wiederholen.

## Dauerhaft einbauen (signieren)

Firefox installiert dauerhaft nur Erweiterungen mit Mozillas Signatur. Die gibt es kostenlos und
„nicht gelistet“ – die Erweiterung erscheint nicht im Add-on-Shop, nur wer die Datei bekommt,
kann sie installieren (praktisch zum Weitergeben an Freunde).

**Einmalig:**
1. Auf https://addons.mozilla.org mit einem Mozilla-Konto anmelden (oder eins anlegen).
2. Unter https://addons.mozilla.org/developers/addon/api/key/ „Neue Zugangsdaten erzeugen“.
   Du bekommst einen **JWT-Aussteller** (`user:…`) und ein **JWT-Geheimnis**.
   Beides ist wie ein Passwort: nicht weitergeben, nicht in Dateien im Projekt speichern.

**Signieren** (PowerShell im Prisma-Ordner, die zwei Werte nur für dieses Fenster setzen):

```
$env:WEB_EXT_API_KEY = "user:…"
$env:WEB_EXT_API_SECRET = "…"
npm run sign-extension
```

Nach ein paar Minuten liegt die signierte Datei in `extension/dist/` (`….xpi`). Die Datei auf
ein Firefox-Fenster ziehen → „Hinzufügen“. Sie bleibt nach jedem Neustart installiert.

**Bei jeder Änderung** an der Erweiterung vorher `"version"` in `manifest.json` erhöhen
(z. B. 0.1.0 → 0.1.1) – Mozilla signiert jede Version nur einmal.

## Chrome, Edge, Opera, Brave (dauerhaft, ohne Signieren)

Gleicher Code, dazu `extension/chromium/` (Manifest V3 und `pageWorld.js`).

1. `npm run build-chromium` → fertiger Ordner `extension/dist/chromium/` (im Paket: „Chrome-Edge-Erweiterung“).
2. Im Browser die Erweiterungen-Seite öffnen (`chrome://extensions`, `edge://extensions`, `opera://extensions`, `brave://extensions`).
3. „Entwicklermodus“ einschalten → „Entpackte Erweiterung laden“ → den Ordner wählen.

Bleibt nach jedem Browser-Neustart drin (Ordner nicht löschen). Der feste Schlüssel im Manifest
sorgt für immer dieselbe Erweiterungs-ID `fnajhplkkhhihpkhhopcdofjiicnfjph` – nur diese lässt das
Dock zu (`bridge.rs`). Nach Änderungen am Code: neu bauen und auf der Erweiterungen-Seite „Neu laden“.

## Prüfen

```
npx web-ext lint --source-dir extension/firefox
```

## Aufbau

| Datei | Aufgabe |
| --- | --- |
| `content.js` | liest auf music.youtube.com das `<video>`-Element: 4× pro Sekunde beim Abspielen, sofort bei Play/Pause/Spulen; holt pro Lied den Songtext von YT Music |
| `pageAccess.js` | Zugriff auf Player, Warteschlange und Einstellungen der Seite – Firefox über `wrappedJSObject`, Chromium über `pageWorld.js` (Anfrage als Attribut am eigenen Element, Ereignis läuft synchron) |
| `background.js` | hält die WebSocket-Verbindung zum Dock, nur solange ein YT-Music-Tab offen ist; liefert Stand und Songtext nach, wenn das Dock neu startet |
| `manifest.json` | Rechte: keine besonderen – nur das Skript auf music.youtube.com |
