# Prisma – YT-Music-Brücke (Firefox)

Meldet Titel, Interpret und die **genaue Position** von YouTube Music an das Prisma-Dock.
Damit laufen Fortschrittsbalken und Songtext exakt mit – und später (Etappe 4) das Musikvideo.

- Verbindet sich nur mit `ws://127.0.0.1:47813` (dein eigener PC). Nichts geht ins Internet.
- Läuft nur auf `music.youtube.com`.
- Die Knöpfe im Dock (Play/Pause, Weiter, Zurück) steuern dann YT Music direkt.

## Einbauen (zum Ausprobieren)

1. In Firefox `about:debugging#/runtime/this-firefox` öffnen.
2. **Temporäres Add-on laden …** klicken.
3. Die Datei `extension/firefox/manifest.json` aus diesem Ordner auswählen.
4. YT Music öffnen (oder neu laden) und ein Lied starten.

Temporäre Add-ons verschwinden, wenn Firefox neu startet – dann Schritt 1–3 wiederholen.
Dauerhaft geht es nur mit einer Signatur von Mozilla (kostenlos, braucht ein Konto auf
addons.mozilla.org: „Eigene Erweiterung, nicht gelistet“ hochladen) oder mit
Firefox Developer Edition.

## Prüfen

```
npx web-ext lint --source-dir extension/firefox
```

## Aufbau

| Datei | Aufgabe |
| --- | --- |
| `content.js` | liest auf music.youtube.com das `<video>`-Element: 4× pro Sekunde beim Abspielen, sofort bei Play/Pause/Spulen |
| `background.js` | hält die WebSocket-Verbindung zum Dock, nur solange ein YT-Music-Tab offen ist |
| `manifest.json` | Rechte: keine besonderen – nur das Skript auf music.youtube.com |
