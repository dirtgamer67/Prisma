# Prisma

Eigenes Glas-Dock für Windows 11, das später die Taskleiste ersetzt.
Der vollständige Plan mit allen Etappen steht in [PLAN.md](PLAN.md).

Der Entwickler lernt gerade programmieren: Erkläre jeden Schritt kurz auf Deutsch (was und warum).

## Aktueller Stand

- Etappe 0 (Setup), 1 (Grund-Dock) und 2 (Taskleiste ersetzen) sind fertig.
- Etappe 3 (Musik) ist fertig: Widget (SMTC), Songtexte (lrclib.net + YT Music), Firefox-Erweiterung.
- Etappe 4 (Musikvideo) ist fertig (wartet auf Bestätigung im Alltag): Musik-Modus auf dem Desktop im Stil von Glass Dock (Video oder verschwommenes Cover, Leuchtrand, große Uhr, Songtext-Zeile, „Läuft gerade“-Liste), Sync gemessen Ø ~23 ms, Start < 1 s, Knopf im Widget, Mini-Player über dem Dock (Klick aufs Widget, Zufall/Wiederholen über die Erweiterung, Spulen, Songtext an/aus), Start-Animation des Musik-Modus, Rand/Balken zur Musik, nächstes Video vorladen. Nicht machbar: Leuchtfarbe live aus dem Video (iframe). 
- Etappe 5 (Kontrollzentrum) ist fertig: Kontrollzentrum + Lautstärke pro App, Schnellsuche, Glas-Startmenü, Tray-Icons mit Überlauf „^“.
- Etappe 6 (Liquid Glass) ist fertig: A Glas-Kontextmenü, B Visualizer, C Themes + Einstellungsfenster mit Reitern, D Liquid-Glass-Effekte.
- Etappe 7 (Extras) läuft: mehrere Bildschirme (gebaut, wartet auf Bestätigung) – ein Dock pro Bildschirm, alle Windows-Taskleisten versteckt, Bildschirmwechsel live. Danach: Extra-Aufgaben des Nutzers.
- Vorbild fürs Design ist das alte „Glass Dock“ des Nutzers (Musik-Pille links, Dock mit Infobereich, Musik-Modus, Glas-Startmenü, Einstellungen mit Reitern).
- Die Taskleiste wird nur **nicht dauerhaft** versteckt (ShowWindow + AppBar). **Keine gespeicherten Windows-Einstellungen ändern.**
- Sicherheitsnetze: Wächterprozess (`prisma.exe --guard <pid>`) und Notfall-Taste **Strg+Alt+Umschalt+T**. Abschaltbar mit `"replaceTaskbar": false` in settings.json. Platz für das Dock wird nur mit `"reserveDockSpace": true` freigehalten (Standard: aus, sonst verschieben sich Fenster).
- Erst zur nächsten Etappe, wenn die aktuelle stabil läuft und committet ist.

## Bekannte Grenzen

- Store-Apps (z. B. WhatsApp, Rechner): Icon fehlt (steckt im App-Paket, nicht in der .exe) → Platzhalter-Buchstabe. Anheften startet sie nicht zuverlässig (bräuchten ihre App-ID).
- Minimierte Store-Apps können als `ApplicationFrameHost.exe` erscheinen.
- Jedes Dock ist eine eigene WebView-Seite (~40–60 MB im Sparmodus) + Grafikspeicher. Der Visualizer pulsiert nur im Haupt-Dock (`api.isMainDock`).
- WebView2 „Speicher sparen“ (`webview_memory.rs`, `MemoryUsageTargetLevel` über webview2-com 0.39 + windows-core 0.62 als `webview2-core` – Versionen müssen zu Tauri/wry passen): Docks ohne Maus darüber (`expanded == false`) oder im Spielmodus, versteckte Suche/Startmenü, versteckte Video-Ebene.
- Alle Taskleisten werden ersetzt (auch `Shell_SecondaryTrayWnd`); Win+A / Win+N gehen weiter. Tray: welche Icons direkt im Dock stehen, entscheidet die Windows-Auswahl (Einstellungen › Taskleiste › Andere Taskleistensymbole); Änderungen dort gelten ab dem nächsten Tray-Ereignis.
- Minimierte Fenster zeigen in der Vorschau kein Bild (DWM liefert keins) → App-Icon als Platzhalter.
- Firefox-Erweiterung ist unsigniert → nur als temporäres Add-on (about:debugging), verschwindet beim Firefox-Neustart. Nach Änderungen an ihr: dort „Neu laden“ + YT-Music-Tab neu laden.
- Musik-Modus: Leuchtfarbe kommt vom Cover, nicht live aus dem Video (iframe lässt sich nicht auslesen). Warteschlange und YT-Music-Zeitstempel nur mit der Firefox-Erweiterung. Beim Abspielen der Video-Fassung können die Zeitstempel um das Video-Intro verschoben sein. Karaoke innerhalb einer Zeile ist geschätzt (Zeitstempel gibt es nur pro Zeile). Für Musikvideo-Fassungen hat YT Music oft keine Zeitstempel → lrclib-Text, der verschoben sein kann (im Mini-Player feinjustieren). Die Erweiterung holt die Video-ID vom YT-Music-Player (`playingId.js`), nicht aus der Adresszeile – die hat beim Stöbern keine. Position/Länge ebenso vom Player (`movie_player.getCurrentTime/getDuration`, `songTime.js`), Spulen per `seekTo`: YT Music spielt Lieder lückenlos im selben `<video>`, dessen Zeit über alle Lieder weiterzählt.
- Firefox-Erweiterung: Objekte der YT-Music-Seite (`wrappedJSObject`) nie direkt mit eigenen Funktionen benutzen (`.map` usw. → „Permission denied“), erst per JSON kopieren. Ein Fehler in `report()` darf den Takt nicht beenden – sonst gilt die Erweiterung nach 3 s als weg und das Video verschwindet.
- Musikvideo: nur auf dem Hauptbildschirm; Hochkant-Videos haben schwarze Ränder (YouTube-Player lässt sich nicht beschneiden); spielt weiter, wenn Fenster den Desktop verdecken (nur Spielmodus pausiert); nach einem Explorer-Neustart ist die Video-Ebene weg (Prisma neu starten).
- Schnellsuche: Alt+Leertaste ersetzt, solange Prisma läuft, das Fenster-Systemmenü (Verschieben/Größe) – ist es schon belegt (z. B. PowerToys Run), geht nur die Lupe.
- Lange Songtext-Zeilen werden im Widget mit „…“ abgeschnitten.
- WebView2 hat `CalculateNativeWinOcclusion` abgeschaltet (tauri.conf.json), sonst zeichnet das Dock nach dem Spielmodus nicht neu.

## Aufbau des Docks

- Zwei Fenster: `main` (durchsichtige WebView mit Icons, Fensterregion = nur der Balken klickbar, beim Hovern das ganze Fenster) und `glass` (ohne Inhalt, Acrylic, liegt genau hinter dem Balken).
- Beide sind Werkzeugfenster (`WS_EX_TOOLWINDOW` + `WS_EX_NOACTIVATE`): nicht in Taskleiste/Alt+Tab, nehmen keinen Fokus.
- Die Oberfläche meldet die Balkenposition per `set_dock_layout`; Rust setzt Region und Glas-Position.
- Laufende Apps: Thread `window-tracker` mit `SetWinEventHook`, 40-ms-Entprellung, Ereignis `running-apps-changed`.
- `main` ist 500 px hoch: unten 190 px Vergrößerungszone, darüber Platz für die Fenster-Vorschau. Beim Hovern = Region aus Zone + Vorschau-Panel.
- Taskleiste ersetzen: das **Dock-Fenster** (`main`) ist als AppBar angemeldet – nie das Glas, das beim Hovern ständig bewegt wird (macht es träge). Shell_TrayWnd wird versteckt und bei SHOW erneut versteckt.
- Fensterregion nur setzen, wenn sie sich ändert (`RegionShape`): SetWindowRgn zeichnet das ganze Fenster neu.
- Vergrößerung ohne CSS-Übergänge: `dockMotion.ts` schickt pro Bild erst die neue Leistengröße an Rust (Glas wird verschoben), wartet auf die Antwort und zeichnet erst dann. Nie mehrere `set_dock_layout` ohne Warten hintereinander – sonst staut es sich und das Glas hinkt hunderte ms hinterher.
- Dock und Glas dürfen nie minimiert bleiben (Win+D/Win+M/„Desktop anzeigen“ minimieren auch Werkzeugfenster → Fenster bei -32000, Dock weg): Unterklasse in `stay_visible.rs` stellt sie bei `SIZE_MINIMIZED` sofort wieder her; Ende des Spielmodus holt sie zusätzlich zurück.
- Spielmodus: entschieden wird nur in `fullscreen.rs` (Tracker-Thread; maximierte Fenster zählen nie – ohne Taskleiste decken sie den ganzen Bildschirm); `ABN_FULLSCREENAPP` ist nur ein Anstoß. Dock bekommt dann leere Region (NICHT verstecken – WebView2 zeichnet sonst nicht neu), Glas wird versteckt.
- Musik: Thread `media-watcher` abonniert SMTC-Ereignisse (kein Polling), sammelt 60 ms und sendet `media-changed`. Der Fortschrittsbalken ist eine CSS-Animation mit `steps()` (1 Schritt/s), kein Timer.
- Firefox-Erweiterung: `content.js` liest das `<video>` (4×/s), `background.js` schickt es an `bridge.rs`. Nur Origin `moz-extension://` wird angenommen. Ihre Position gewinnt (`media_merge.rs`); an die Oberfläche geht nur, was sich wirklich ändert (Titel, Pause, über 300 ms Abweichung). Ist die Erweiterung die Quelle, gehen Play/Pause/Weiter über sie statt über SMTC.
- Songtexte: Die Erweiterung fragt YT Music als Handy-App (`ANDROID_MUSIC`, `ytLyrics.js`) – dort gibt es Zeitstempel pro Zeile (meist Musixmatch), die genau zur gespielten Audiospur passen. `get_lyrics` lädt parallel lrclib.net (abschaltbar mit `"lyrics": false`) und wartet per Condvar max. 4 s auf die Erweiterung (`bridge::youtube_lyrics`). Vorrang in `lyrics::pick`: YT-Zeitstempel > lrclib-Zeitstempel > Text ohne Zeiten. Die Zeile wechselt per `setTimeout` genau zum nächsten Zeitstempel.
- Mini-Player (`MiniPlayer.svelte`): Panel über dem Balken im `main`-Fenster. Klick auf den Titel im Musik-Widget fährt ihn aus/ein (Svelte-Übergang `|global`, unabhängig vom Musik-Modus), „ד fährt ihn ein; weg während einer Fenster-Vorschau. Songtext feinjustieren (`LyricsOffset.svelte`, ±0,25 s, Klick auf den Wert = zurück): Versatz pro Video-ID bzw. Interpret+Titel in settings.json `lyricsOffsets` (`lyrics_offset.rs`, max. 300 Lieder, ±10 s) → Ereignis `lyrics-offsets`; `nowPlaying` verschiebt die Zeilen (`shiftLines`). Songtext-Knopf → `set_lyrics_visible` → settings.json `showLyrics` + Ereignis `lyrics-visible` (Musik-Modus blendet die Zeilen aus, Widget zeigt den Interpreten). Er zählt zum klickbaren Bereich, solange er im DOM ist (auch beim Einfahren). Zufall/Wiederholen: Die Erweiterung liest die Attribute `shuffle-on`/`repeat-mode` der YT-Music-Leiste (→ `MediaInfo.shuffle`/`repeat`, `null` = unbekannt → Knöpfe ausgeblendet) und drückt bei den Aktionen `shuffle`/`repeat` deren Knöpfe. Spulen: Balken klicken/ziehen (Pfeiltasten ±5 s) → Befehl `media_seek` → Erweiterung setzt `video.currentTime`, sonst Windows `TryChangePlaybackPositionAsync`. Panels über dem Balken haben nur einen kleinen Außenschatten (passt in die 28 px Luft der Klickfläche).
- Musikvideo: Fenster `video` (Route `/video`) hängt als Kind-Fenster IM Hintergrund-`WorkerW` (unter Progman, unter den Icons `SHELLDLL_DefView`) – `wallpaper.rs`. Direkt unter Progman malt WebView2 trotz richtiger Reihenfolge über die Icons. Im WorkerW liegt es oben (`HWND_TOP`, auch nach jedem Zeigen), also über Live-Wallpaper-Programmen. Die Seite ist der Musik-Modus (`MusicScene.svelte`): Cover verschwommen als Hintergrund, darüber das Video nur, solange es wirklich läuft (bei Pause ausgeblendet – YouTube zeigt sonst Titel und Play-Knopf), Leuchtrand + Uhr in der Cover-Farbe, aktuelle Songtext-Zeile im Karaoke-Stil (`SceneLyrics`: Wörter leuchten nacheinander auf, reine CSS-Animationen) + nächste Zeile klein darunter, Warteschlange (`SceneQueue`, kommt als Nachricht `queue` von der Erweiterung → `queue.rs` prüft Bild-Adressen → Ereignis `queue-changed`). Das Fenster ist nur sichtbar, solange der Modus an ist und Musik da ist. Leuchtrand-Puls und Balken in „Läuft gerade“ folgen der Musik: `audio_capture.rs` hört per WASAPI-Loopback (cpal) mit, was aus den Lautsprechern kommt – nur solange das Video-Fenster sichtbar ist –, `audio_meter.rs` macht daraus Bass/Mitten/Höhen (30×/s, lautstärkeunabhängig, getestet) → Ereignis `audio-levels` → CSS-Variablen `--bass/--mid/--high` + Klasse `.live` an `.scene` (direkt am Element, kein Svelte-Zustand). Beim Zeigen spielt `sceneIntro.ts` eine Start-Animation (nur Durchsichtigkeit/Bewegung, keine Filter – die ruckeln auf bildschirmgroßen Ebenen) über `element.animate` auf bildschirmgroßen Ebenen (`.layer`) – nichts wird neu eingehängt, das Video lädt also nicht neu. Beim Ausschalten spielt die Seite erst die Schluss-Animation und versteckt sich dann selbst (`set_video_visible(false)`); Rust versteckt das Fenster nur als Sicherheitsnetz nach 2,5 s. Das Video-Fenster ist durchsichtig (`transparent(true)`, dunkle Grundfarbe auf der Hintergrund-Ebene), so blendet die Szene weich ins Desktop-Hintergrundbild über. Spielmodus versteckt sofort ohne Animation. YouTube blendet nach jedem (Wieder-)Start ~3 s Titel/Knöpfe ein → das Video wird erst danach gezeigt (`REVEAL_AFTER_MS`), Untertitel aus (`cc_load_policy=0` + `unloadModule`). Vorladen: `SceneVideos.svelte` hält zwei `MusicVideo` in festen Plätzen (`videoSlots.ts`, getestet; iframes nie im DOM verschieben – sie laden sonst neu); ~5 s vor Liedende startet der freie Platz als `standby` unsichtbar ab 0 s das Video des nächsten Lieds (`nextMusicVideoId`, sucht die Erweiterung im Voraus), beim Wechsel tauschen die Rollen und das Video springt an die Musik-Stelle. Die Erweiterung erkennt das laufende Lied der Warteschlange an der Player-Video-ID (das `selected`-Attribut von YT Music bleibt hängen). Die Erweiterung sucht pro Lied das offizielle Video bei YT Music (`videoMatch.js`) und schickt `musicVideoId` mit. Der YouTube-Player läuft im iframe und wird nur per postMessage gesteuert (kein YouTube-Skript in unserer Seite, `youtubeEmbed.ts`). `videoSync.ts` regelt nach (2×/s, nur solange Musik läuft). An/aus: Video-Knopf im Widget → `set_music_video_enabled` → settings.json `musicVideo` + Ereignis `music-video-enabled`.
- Kontrollzentrum (`ControlCenter.svelte`, Panel rechts über dem Balken, nie zusammen mit dem Mini-Player): Klick auf Netz-/Lautsprecher-Symbol (`StatusIcons`, Mausrad = Lautstärke ±2 %). Gesamtlautstärke über Core Audio (`audio_volume.rs`), live per COM-Rückruf (`audio_watch.rs`, `#[implement]`, auch bei Gerätewechsel) → Ereignis `master-volume`. Pro App: Ton-Sitzungen des Standardgeräts, pro .exe zusammengefasst (`audio_sessions.rs`, getestet; Prisma selbst ausgeblendet), wird beim Öffnen geladen. Netz/Funk: `network.rs` (NetworkInformation + Radio, Ereignisse statt Polling) → `network-changed`; WLAN/Bluetooth schaltet nur der Nutzer per Kachel (`RadioTiles`); der Pfeil › daneben klappt die Liste auf/zu: `WifiList` (`wifi.rs`: Suche per WiFiAdapter, gleiche SSIDs zusammengefasst, getestet; bekannte Netze verbinden direkt, für ein Passwort öffnet sich `ms-availablenetworks:` – das Dock nimmt keine Tastatur; ohne Standortzugriff für Desktop-Apps liefert Windows keine Liste → Hinweis + Link) und `BluetoothList` (`bluetooth.rs`: gekoppelte + Geräte in der Nähe, klassisch und LE, getestet; Koppeln ohne PIN per PairAsync, sonst Einstellungen). Langsame Aufrufe über `spawn_blocking`. Panel meldet Höhenänderungen per ResizeObserver. Regler gedrosselt (`throttle.ts`). Klick außerhalb des Docks schließt es (und den Mini-Player): `outside_click.rs` setzt einen Maus-Haken (`WH_MOUSE_LL`, eigener Thread) nur, solange das Panel offen ist → Ereignis `outside-click`; Klicks aufs sichtbare Dock (WindowFromPoint → Dock-Fenster) zählen nicht. Befehle in `control_commands.rs`; `open_settings` öffnet nur feste ms-settings-Seiten.
- Kalender + Timer im Kontrollzentrum (zweite Kachel-Reihe `ToolTiles`): `CalendarView` (Monatsraster mit KW, bundesweite Feiertage, Mausrad blättert; `calendar.ts` getestet). Timer läuft in Rust (`timer.rs`, getestet): Thread `timer` schläft per Condvar genau bis zum Ablauf (kein Polling), Befehle `get_timer`/`timer_action`, Ereignisse `timer-changed`/`timer-done`. Oberfläche: `timerState.svelte.ts` (zählt nur sichtbar und laufend 1×/s herunter), `TimerView` (Ring, Schnellwahl), `timerFormat.ts` (getestet). Ablauf: nur das Haupt-Dock spielt den Glas-Gong (`chime.ts`, Web Audio) und öffnet das Panel `alarm` (`TimerAlert`, geht nach 60 s zu).
- Extras: Klick auf die Dock-Uhr öffnet das Kontrollzentrum mit dem Kalender; läuft ein Timer, steht neben der Uhr eine Glas-Pille (`TimerPill`, Mini-Ring + Restzeit, Klick = Timer-Ansicht). `toggleControl(barRight, view)`: Uhr/Pille schalten ein offenes Panel nur um (`controlRequest`), das Lautsprecher-Symbol schließt immer. Mausrad auf dem Lautsprecher zeigt die Lautstärke-Blase (`VolumeBubble`, Panel `volume`, nur wenn sonst nichts offen ist, geht nach 1,4 s zu).
- Aufklapp-Fenster (`popup_window.rs`): Suche und Startmenü sind eigene Fenster, weil das Dock nie den Tastatur-Fokus nimmt. Schließen bei Esc, Fokusverlust, Klick neben das Panel; ein Klick auf den Dock-Knopf bis 0,4 s nach dem Schließen öffnet nicht neu (= zweiter Klick schließt). `hide_popups` schließt beide (auch nach dem Öffnen eines Ergebnisses).
- Glas-Startmenü (`StartMenu.svelte`, Route `/start`, `start_commands.rs`): Start-Knopf öffnet es über dem linken Balkenende (Windows-Taste öffnet weiter das Windows-Startmenü). Suchfeld = dieselben Ergebnisse wie die Schnellsuche (`SearchResults.svelte`, `search/activate.ts`), angeheftete Dock-Apps als Kacheln, alle Apps A–Z (`startMenu.ts`, getestet), Ein/Aus-Menü (`PowerMenu`, `power.rs`: Sperren per LockWorkStation, sonst feste shutdown.exe-Aufrufe – nie selbst testen). Icons von Verknüpfungen löst `shortcut.rs` selbst auf (IShellLinkW; die Shell schafft es in Hintergrund-Threads oft nicht).
- Schnellsuche: Fenster `search` (Route `/search`, `search_window.rs`). Öffnen per Lupe im Dock (`SearchButton`) oder Alt+Leertaste (`RegisterHotKey` im Thread `search-hotkey`, nur solange Prisma läuft); schließt bei Esc, zweitem Klick auf die Lupe (Klick kurz nach dem Fokusverlust öffnet nicht neu), Fokusverlust, Klick neben das Panel oder nach dem Öffnen. Einträge liest `search_index.rs` bei jedem Öffnen frisch: Apps = Startmenü- und Desktop-Verknüpfungen (.lnk/.url, ohne Deinstallieren/Readme) + „Alle Apps“ von Windows (`apps_folder.rs`: `shell:AppsFolder` mit Store-Apps und Steam-/Epic-Spielen, ohne Webseiten/Handbücher; Pfad `shell:AppsFolder\<App-ID>` startet per ShellExecute ohne Arbeitsordner, Icon per IShellItemImageFactory; Lesen dauert ~0,3 s → gemerkt, beim Start vorgelesen, älter als 10 s = im Hintergrund neu; Spiele heißen in der Liste „Spiel“) + Dateien (Zuletzt verwendet, Desktop/Dokumente/Downloads bis 3 Ordner tief, max. 4000). Bewertung, Rechner (eigener Formel-Leser, kein eval), Einheiten und Ergebnisliste in `src/lib/search/` (getestet). Websuche (Google) nur auf Enter/Klick.
- Tray-Icons (`tray_host.rs`, Thread `tray-host`): eigenes unsichtbares Fenster der Klasse `Shell_TrayWnd` (Titel „Prisma Tray“, TOPMOST, damit `FindWindow` es zuerst findet) + Rundruf `TaskbarCreated` → Programme melden ihre Icons bei uns an. JEDE Nachricht geht unverändert an das Explorer-`Shell_TrayWnd` weiter (`taskbar::explorer_tray` überspringt unser Fenster) – Windows bleibt synchron, auch nach Absturz. `tray_data.rs` liest SHELLTRAYDATA/NOTIFYICONDATA (Handles 32 Bit) und führt die Liste (getestet); Icons sofort in PNG wandeln (Handle gehört dem Programm). Ereignis `tray-changed` (80 ms gesammelt). Klicks (`tray_click.rs`) schicken die Rückruf-Nachricht wie die Taskleiste (Version 4: NIN_SELECT/WM_CONTEXTMENU). Nur mit `replaceTaskbar`; abschaltbar mit `"trayIcons": false`. Überlauf: in Windows angeheftete Icons (`tray_promotion.rs` liest HKCU\Control Panel\NotifyIconSettings `ExecutablePath`/`IsPromoted` – NUR lesen, getestet) stehen direkt im Dock (`TrayIcons`), der Rest im Glas-Panel hinter „^“ (`TrayOverflow`, schließt nach einem Icon-Klick, zweitem Klick auf „^“ oder Klick außerhalb). Gemeinsamer Stand: `trayState.svelte.ts`.
- Visualizer im Dock: `audio_capture.rs` hört aus zwei Gründen mit – Musik-Modus sichtbar (`set_scene`) oder Musik spielt (`set_playing` aus media.rs) bei aus­geschaltetem Spielmodus (`set_game_mode`) und `"visualizer": true` – und schickt `audio-levels` nur an die Fenster, die es gerade brauchen. Im Dock setzt `dockPulse.ts` (Svelte-Aktion am Balken) `--bass/--mid/--high` + Klasse `.live` direkt am Element; `.bar::after` leuchtet innen in der aufgehellten Cover-Farbe (`--pulse-rgb`). Kostet ~0,3 % CPU, nur solange Musik spielt.
- Themes (`theme.rs`, `theme.ts`, getestet): settings.json `theme` = Tönung (#rrggbb), Farbe deckt (Balken und Panels in GENAU derselben Farbe: `--glass-tint` = `--panel-bg`, sonst passt die Blasen-Animation nicht), Unschärfe (0 = Acrylic aus; sonst Acrylic + Durchsichtigkeit des ganzen Glas-Fensters per `WS_EX_LAYERED` – Windows kann die Stärke des Weichzeichners selbst nicht ändern), Glanz, Ecken (rund/klein/eckig = DWM-Eckenstufen, nichts anderes, sonst passen Glas und CSS nicht zusammen). `set_theme` prüft (`sanitize`), `glass_theme.rs` setzt Acrylic/Durchsichtigkeit/Ecken am Glas-Fenster, dann Ereignis `theme-changed`; `routes/+layout.svelte` setzt daraus CSS-Variablen in JEDEM Fenster. Vorlagen in `theme.ts`.
- Echtes Glas (`hyperglass/`, Vorbild „HyperGlass“ in RustyFiles, Schalter „Echtes Glas“ = settings.json `realGlass`, gilt nach Neustart): Statt Acrylic zeichnet Prisma das Glas von `glass(-N)`, `pglass(-N)`, `search-glass`, `start-glass` auf ALLEN Bildschirmen selbst. `screens.rs` hält eine Aufnahme pro Bildschirm (abgeglichen beim Start und in `docks::rearrange`), `capture.rs` liest per Windows.Graphics.Capture (nur bei Änderungen, ruhig höchstens 15 Bilder/s, 60 solange sich eine Glas-Form in den letzten 0,5 s geändert hat – NICHT am Warten erkennbar, ein bewegter Hintergrund liefert ständig Bilder), die Grafikkarte verkleinert per Mipmaps auf 1/8; `render.rs` (getestet) zeichnet weich und bricht den Hintergrund am Rand (Abstandsfeld der runden Rechtecke, Farbsäume, Lichtrand); `paint.rs` + `layered.rs` zeigen es per UpdateLayeredWindowIndirect. Neu gezeichnet wird nur ein Glas, dessen Bildschirm ein neues Bild hat oder dessen Form sich geändert hat (sonst zeichnete jedes Bild alle Gläser aller Bildschirme). Jedes Glas wird nur EINMAL vorbereitet (Layered-Bit aus/an während des Zeichnens → „Falscher Parameter“). Glas-Fenster brauchen dafür eine Umleitungs-Bitmap (`transparent(false)` beim Anlegen) und frisches `WS_EX_LAYERED` ohne SetLayeredWindowAttributes (`prepare`). Glas UND die Prisma-Fenster davor sind per `WDA_EXCLUDEFROMCAPTURE` aus jeder Aufnahme genommen (sonst sähe das Glas sich selbst/die Icons) → Prisma fehlt auf Screenshots und Aufnahmen, solange „Echtes Glas“ an ist (zum Prüfen: Umgebungsvariable `PRISMA_DEBUG_CAPTURE=1` lässt es drin – das Glas sieht sich dann aber selbst). Klappt die Aufnahme nicht, bleibt alles bei Acrylic. Kostet ~0,5 % CPU mit drei Bildschirmen und bewegtem Hintergrund. Schalter „Tönung“ (Theme `tinted`): aus = Glasflächen fast farblos (`UNTINTED_ALPHA`), nur mit Glas dahinter.
- Scrollbalken: Glas-Look für alle Fenster in `glass.css` (`::-webkit-scrollbar`). Nie `scrollbar-width`/`scrollbar-color` setzen – dann ignoriert Chromium diese Regeln (schwarzer Standard-Balken).
- 3D-Glas (nur mit „Lichteffekte“): dicke Kante per Innenschatten (Linse am Rand, Glanz oben, Kaustik unten, dunkle Fuge) + spiegelnder Ring mit Regenbogen unten (`.lg::after` bzw. `<span class="glass-rim">` in `.bar-rims` im Balken, Maske lässt nur den Rand stehen) – `material.css`/`liquid.css`.
- Liquid-Glass-Effekte (`styles/liquid.css`): nur mit Klasse `liquid` an <html> (Theme `light`, Schalter „Lichteffekte“). Lichtfleck folgt der Maus (`--light-x` direkt am Balken in `onPointerMove`), Glas-Dicke per Innenschatten, Icons federn beim Klick (CSS-Übergang auf dem Bild, nicht auf `.visual` – dessen transform gehört dockMotion). Reines CSS, keine Timer.
- Liquid Glass in allen Fenstern: Theme-Felder `panels`/`windows`/`scene` (an/aus je Bereich), `variant` (`regular`/`clear`), `reduceTransparency`; `panel_glass()`/`window_glass()` in theme.rs gelten nur mit Unschärfe > 0 und ohne „Transparenz reduzieren“. CSS-Material in `styles/material.css` (Klassen `lg`, `lg-window`, `lg-clear`; Variablen `--panel-bg`/`--window-bg`/`--scene-bg` aus `theme.ts`), Lichtfleck `liquidLight.ts`. CSS-`backdrop-filter` kann den Desktop hinter einer durchsichtigen WebView NICHT weichzeichnen – echtes Glas ist immer ein eigenes Acrylic-Fenster ohne Inhalt dahinter: Panels über dem Balken → `panel_glass.rs` (`pglass`/`pglass-N`, Region = Vereinigung runder Rechtecke der offenen Panels, aus `set_dock_layout`); Suche/Startmenü → `window_glass.rs` (`search-glass`/`start-glass`, Form meldet `glassShape.ts` per `set_glass_shape`; die Blase startet beim Rust-Ereignis `start-opened`/`search-opened`, nicht bei `visibilitychange` – das kommt bei versteckten WebView-Fenstern nicht zuverlässig). Acrylic direkt am WebView-Popup malt eine Titelleiste und ignoriert die Fensterregion. Diese Gläser werden per `SetWindowPos`/`ShowWindow` gezeigt und versteckt – Tauris `hide()` wirkt dann nicht. Kein Aufblitzen beim Öffnen (versteckte Fenster behalten ihr letztes Bild): beim Verstecken leert `hyperglass::hide` das Glas-Bild (`paint::clear`), `window_glass::hide` vergisst die Form, und `popup_window::hide` schickt `popup-hidden` → `glassShape.ts` stellt das Panel auf „zu“ (leerer clip-path, meldet keine Form), bis `*-opened` die Blase startet. Einstellungsfenster: Acrylic direkt (normales Fenster), darauf Glas-Material `lg lg-window` + Lichtfleck; kleine Glas-Teile in `material.css`: `lg-chip` (Karten, Reiter, Segmente; `.active` = dickeres Glas), `lg-switch` (Schalter), `lg-range` (Regler). Wie stark das Glas weichzeichnet, sagt `blur` (Durchsichtigkeit des Glas-Fensters) – bei sehr kleinen Werten wirkt jedes Glas unsichtbar.
- Hals zwischen Balken und Panel – EINE Glasform statt drei Teile (Vorbild Apples `GlassEffectContainer`: nahe Glasformen verschmelzen): `glassMerge.ts` (getestet) rechnet Abstandsfelder (rundes Rechteck, Kreis) und verschmilzt Panel, zwei Tropfen und Balken per weichem Minimum `smin(smin(Panel, oberer Tropfen, fillet), smin(Balken, unterer Tropfen, fillet), bridge)`; `neckOutline` zieht per Marching Squares nur den Hals-Teil als SVG-Pfad heraus (Füllung + Außenkante + wo er Panel/Balken berührt). `neckFlow.ts` (getestet) = Ablauf: Öffnen dick verbunden → Tropfen rücken auseinander, Taille schnürt sich erst kurz vor `BREAK_TIME` ein und reißt → Reste werden mit einem Wippen eingesogen (`absorb`); Schließen: Tropfen wachsen aus dem Nichts einander entgegen, die Form wird ins Dock gesogen (ohne Abheben). `bridge` nie größer als der Abstand Panel ↔ Balken (sonst verschmelzen die flachen Kanten zur Wand). `PanelNeck.svelte`: ein SVG über allem, pro Bild Füllung (`--panel-bg`) + eigene Lichtkante (in der Füllung geclippt), nur während der Animation. Damit es wie ein Stück aussieht, haben Panel und Balken am Hals-Fuß eine Lücke in ihrer Lichtkante (`--neck-mask`, radialer Verlauf, je nach Höhe der Nase schwächer): Balken-Kanten liegen deshalb in `.bar-rims` (eigenes Element mit Maske), das Panel bekommt während des Morphs einen Glas-Körper `.morph-body > .morph-rim` (bubble.ts) in der sichtbaren Clip-Form – die eigene Kante des Panels würde der clip-path nur unten zeigen. Echtes Glas: `neckScene.ts` merkt die Form, `Dock.svelte` schickt sie während der Animation als `neck` mit `set_dock_layout`; `neck_glass.rs` (getestet) rechnet sie in Fenster-Pixel, `hyperglass/merge.rs` (getestet, gleiche Formel) verschmilzt im Renderer – Panel-Glas (Region + Hals-Rechteck bis zur Balken-Oberkante) und Balken-Glas zeichnen dasselbe Feld und treffen sich nahtlos. Mit Acrylic kein Glas unter dem Hals (Region wäre ein Rechteck). Leistung: PanelNeck misst pro Bild erst alles, dann schreibt es (sonst erzwungenes Layout mitten im Bild), setzt `--neck-mask` direkt an `.bar-rims`/`.morph-rim` (eine Variable an `.bar` oder am Panel ließe alle Icons bzw. den ganzen Panel-Inhalt neu stylen), kein SVG-Weichzeichner, Umriss im 1,5-px-Raster (~0,4 ms). Hals-SVG ohne z-index: über den Panels, aber UNTER dem Dock – vergrößerte Icons ragen aus dem Balken und stehen vor dem Hals (darüber flackerte das Menü). Blase, Hals und Glas lesen denselben Fortschritt (`setMorphProgress` im Tick von bubble.ts → `morphProgress`/`clippedShape`) – mit eigenen Uhren verschwand der Hals beim Schließen manchmal vor der Blase. Echtes Glas: ändert sich nur der Hals (gleiches Hintergrundbild), zeichnet `paint.rs` nur dessen Bereich neu (`shape_only`), und `render.rs` verschmilzt nur innerhalb von `merge::bounds`.
- Glas-Morph der Panels (`morph.ts` getestet, `bubble.ts`; Vorbild: Vorführung des Nutzers mit dem alten Glass Dock): aus dem angeklickten Knopf (`setMorphAnchor` per pointerdown im Dock) wächst ein LEERER Glas-Tropfen, wird zur Pille, federt zur Panel-Form auf, erst dann blendet der Inhalt ein (`--content-o`, Klasse `morphing`); Schließen rückwärts. Nur `clip-path: inset(… round …)` – der Inhalt wird nie verzerrt. Öffnen: weiches Wachsen (smootherstep), danach Gelee (`jelly`: abklingendes Nachschwingen, Höhe/Breite im Gegentakt; über die Endgröße hinaus per CSS `scale`), die Form schwebt beim Öffnen per CSS `translate` um bis zu `LIFT_PX` über dem Balken und plumpst federnd zurück (Schließen ohne Abheben) – dazwischen der Hals (siehe oben; `clippedShape` liefert die sichtbare Form samt Radius). Beim Abreißen und beim Einsaugen am Ende des Schließens wackelt der Balken wie Gelee (`dockJelly.ts`, Web-Animation auf `scale`, endet vor `BUBBLE_FOLLOW_MS`, damit das Glas danach wieder genau sitzt). Schließen ruhig ohne Wackeln. Die Dock-Panels setzen die Form pro Bild per `tick` und messen dabei die Panel-Größe neu (das Kontrollzentrum wächst beim Öffnen noch, weil die App-Liste nachlädt – mit der Startgröße wurde daraus ein dünner Strich). Die sichtbare Form fürs Glas (`clippedRect`) wird aus der Zeit berechnet (`trackMorph`), nicht aus getComputedStyle gelesen. Zwischen Einhängen und Vermessen (bubble.ts misst erst im nächsten Microtask) ist das Panel per `pendingMorph` unsichtbar fürs Glas – sonst blitzte für ein Bild das volle Panel-Glas auf. Startmenü/Suche nutzen dieselbe Rechnung (`glassShape.ts`, `element.animate`). Das echte Glas folgt der sichtbaren Form (`clippedRect`): `glassFollow.ts` (getestet) meldet pro Bild `set_dock_layout`, nie zwei Meldungen gleichzeitig; danach eine Schlussmeldung. Klickfläche bleibt voll groß mit 28 px Luft (`PANEL_OVERSHOOT`). Abschaltbar mit dem Theme-Schalter `bubbles` (Klasse `no-bubbles`, `bubblesOff()`).
- Glas-Uhr im Musik-Modus (`SceneClock.svelte`, `glassDigits.ts`): Ziffern als SVG-Maske über einem `backdrop-filter`-Körper (Cover/Video scheinen weichgezeichnet durch), Randbrechung wie beim echten Glas per SVG-Filter `clock-refract` im backdrop-filter (`feDisplacementMap` je Farbkanal = Farbsaum; Karte aus der Ziffern-Form, `glassRefract.ts` getestet, pro Minute neu), Glas-Körper ohne Tönung (klares Glas, nur Hauch Glanz oben, wenig Weichzeichnen – das Video soll durchscheinen), Glanz + Lichtrand per SVG-Filter (Fläche minus erodierte Fläche – ein Kontur-Strich zeigte innere Linien überlappender Glyphen), Rand atmet mit `--bass`. `--scene-glass` (theme.ts) = 0 → klassische Ziffern.
- Einstellungsfenster (`settings_window.rs`, Route `/settings`, `SettingsWindow.svelte` mit Reitern Darstellung/Musik/Dock/Info): Zahnrad im Startmenü. Wird beim Öffnen erzeugt und beim Schließen zerstört (kein RAM, solange zu). Fenster mit WebView NUR in `async`-Befehlen erzeugen – synchron blockiert es unter Windows (weißes Fenster). Schalter über `set_app_setting` mit fester Namensliste; Taskleiste/Platz/Tray gelten nach Neustart.
- Mehrere Bildschirme (`docks.rs`, `monitors.rs` getestet): Hauptbildschirm = `main` + `glass`, jeder weitere = `dock-N` + `glass-N` (Nummern nie wiederverwenden – ein geschlossenes Fenster belegt seinen Namen noch kurz), gleiche Oberfläche. Befehle der Oberfläche (`set_dock_layout`, `show_thumbnails`, `toggle_start_menu`, `watch_outside_clicks`) wirken auf das aufrufende Dock (`WebviewWindow`-Parameter). Nur `main` ist AppBar. WM_DISPLAYCHANGE/WM_DPICHANGED (Unterklasse an jedem Dock) → Thread `display-watch` sammelt 800 ms → `rearrange`: gleiche Anzahl = nur neu platzieren, sonst Neben-Docks neu bauen; Taskleisten/Arbeitsbereiche, Video-Ebene, Spielmodus nachziehen. Unterklassen nur im Haupt-Thread (`dock_glass::on_main_thread`). Spielmodus pro Bildschirm (`fullscreen.rs` prüft Vordergrund + Fenster in der Mitte jedes Bildschirms → `appbar::set_fullscreen_monitors`); Musikvideo/Mithören hängen nur am Hauptbildschirm. WICHTIG: `listen` in der Oberfläche hört auf JEDES Ziel – `emit_to` an mehrere Docks käme mehrfach an. Deshalb `emit` an alle; der Außenklick trägt den Namen des angeklickten Docks (api.ts filtert). Suche öffnet auf dem Bildschirm mit dem Mauszeiger.
- Jarvis (Sprachassistent des Nutzers, eigenes Python-Programm in `Dokumente\Jarvis`, Kopie von `Downloads\jarvis_mark2`, KEIN Git): Kugel im Dock neben der Lupe (`JarvisButton`, nur wenn `jarvis.py` dort liegt und settings.json `jarvis` an ist – gilt nach Neustart). `jarvis.rs` lauscht NUR auf 127.0.0.1:47814 und legt beim Start einen Zufallsschlüssel in `%APPDATA%\prisma\jarvis.token`; Jarvis' Modul `jarvis_prisma.py` verbindet sich von selbst (läuft Prisma nicht: leise neu versuchen, 2–30 s), meldet sich mit `{"hallo": Schlüssel}` und schickt JSON-Zeilen mit dem, was sonst sein Fenster zeigt – abgegriffen am Boten `jarvis_gui.Bote` (`weiterleiten`). `jarvis_protocol.rs` (getestet) lässt nur feste Meldungen durch (zustand, du, antwort*, frage*, meldung, farbe, pegel; Texte ≤ 4000 Zeichen) → Ereignisse `jarvis-event`/`jarvis-connected`. Pegel nur beim Zuhören/Sprechen (≤ 15/s) → CSS-Variable `--jarvis-level` direkt am Element (`jarvisState.svelte.ts`, Svelte-Aktion `level`). Stand: `jarvisEvents.ts` (getestet). Kugel: Klick (wartet 260 ms auf Doppelklick) = sprechen, Doppelklick = stopp, Rechtsklick = Jarvis-Fenster zeigen/verstecken (`Oberflaeche.sichtbar_umschalten`). Läuft Jarvis nicht, startet Klick ihn: `pythonw jarvis.py --prisma` im Jarvis-Ordner (ohne Konsole, Fenster versteckt, 45 s Startsperre). Panel `JarvisPanel` (Panel-Name `jarvis`): Zustand, „du“, Antwort (wächst mit), Rückfrage mit Ja/Nein, Stopp/Fenster; geht von selbst auf, wenn Jarvis zuhört/denkt/spricht/fragt (nur beim Wechsel ruhig→aktiv, verdrängt kein anderes Panel), zu 15 s nach fertiger Antwort (nicht bei Maus darüber). Tabellen/Bilder (`zeige`) öffnen Jarvis' eigenes Fenster. Schreiben: Schnellsuche/Startmenü zeigen „An Jarvis schicken“ (mit „Jarvis, …“ ganz oben, sonst vor der Websuche; `results.ts` `jarvisQuestion`) → Aktion `senden` → Jarvis' `kern.auftrag(text, getippt=True)`. Kugel/Panel animieren nur `transform`/`opacity` (Leuchten als `::before`), ruhig gar nicht – animierte Schatten/Filter malten das Dock ständig neu (Ruckeln). Jarvis' erster Start lädt laut seiner Anleitung ~10 GB (natürliche Stimme) im Hintergrund.
- Fenster-Vorschau: Oberfläche zeichnet Karten und meldet Platzhalter-Rechtecke; Rust legt DWM-Live-Miniaturen darauf (`thumbnails.rs`).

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
  lib/dockMotion.ts          Takt der Vergrößerung: erst Glas verschieben, dann zeichnen (getestet)
  lib/dockItems.ts           angepinnte + laufende Apps zu Dock-Einträgen zusammenführen
  lib/theme.ts               Theme-Vorlagen und CSS-Variablen (getestet)
  lib/dockPulse.ts           Visualizer: Musik-Pegel → CSS-Variablen am Balken (getestet)
  lib/dockMenu.ts            Einträge des Glas-Kontextmenüs (getestet)
  lib/previewHover.ts        wann die Fenster-Vorschau auf-/zugeht (getestet)
  lib/mediaClock.ts          Wiedergabe-Position zwischen zwei Meldungen weiterrechnen (getestet)
  lib/coverColor.ts          Akzentfarbe aus dem Albumcover (getestet)
  lib/lyrics.ts              LRC-Songtexte zerlegen, aktuelle Zeile finden (getestet)
  lib/lyricWords.ts          Zeile in Wörter/Zeichen zerlegen + Zeitplan fürs Karaoke-Aufleuchten (getestet)
  lib/nowPlaying.svelte.ts   gemeinsamer Musik-Stand: Wiedergabe, Cover-Farbe, Songtext, aktuelle Zeile
  lib/videoSync.ts           Musikvideo nachregeln: Tempo oder Sprung, Sync-Statistik (getestet)
  lib/videoSlots.ts          zwei Player-Plätze: sichtbar + vorladen, Zeitpunkt fürs Vorladen (getestet)
  lib/youtubeEmbed.ts        YouTube-Player im iframe per postMessage (getestet)
  lib/videoSwitch.svelte.ts  Schalter aus settings.json für alle Fenster: Musik-Modus (musicVideo), Songtext (showLyrics)
  lib/controlState.svelte.ts Stand fürs Kontrollzentrum: Gesamtlautstärke, Netz/Funk
  lib/search/                rank.ts (Treffer bewerten), calc.ts (Rechner), units.ts (Einheiten), results.ts (Ergebnisliste) – getestet
  routes/search/+page.svelte Seite des Suchfensters (SearchPanel)
  routes/start/+page.svelte  Seite des Startmenüs (StartMenu)
  routes/settings/+page.svelte Seite des Einstellungsfensters (SettingsWindow)
  lib/startMenu.ts           alle Apps nach Anfangsbuchstaben (getestet)
  lib/throttle.ts            Regler drosseln, letzter Wert kommt immer an (getestet)
  lib/dockPanels.svelte.ts   welches Panel über dem Balken offen ist (Kontrollzentrum, Mini-Player, Tray-Überlauf, Glas-Menü – immer höchstens eins), Klick außerhalb, klickbare Rechtecke
  lib/trayState.svelte.ts    gemeinsamer Stand der Tray-Icons (Dock-Leiste + Überlauf)
  lib/sceneIntro.ts          Start- und Schluss-Animation des Musik-Modus (Web-Animations-API, getestet)
  lib/components/            Dock, DockIcon, Clock, StartButton, PreviewPanel, MediaWidget,
                             MiniPlayer, ControlCenter, RadioTiles, ToolTiles, CalendarView, TimerView, TimerAlert, TimerPill, VolumeBubble, JarvisButton, JarvisPanel, PanelNeck, WifiList, BluetoothList, SearchPanel, SearchResults, SearchButton, DockPanels, GlassMenu, SettingsWindow, ThemeSettings, SettingToggle, StartMenu, PowerMenu, TrayIcons, TrayButton, TrayOverflow, StatusIcons, NetIcon, SpeakerIcon, VolumeSlider, MusicScene (Musik-Modus), SceneVideos (zwei Player-Plätze), MusicVideo (YouTube-Player), SceneClock, SceneQueue, SceneLyrics
  routes/video/+page.svelte  Seite des Video-Fensters hinter den Desktop-Icons
  lib/styles/glass.css       Glas-Optik
  lib/styles/liquid.css      Liquid-Glass-Effekte (Lichtfleck, Glas-Dicke, Federn)
  lib/styles/material.css    Liquid-Glass-Material für Panels und Fenster (lg, lg-window, lg-clear)
  lib/liquidLight.ts         Lichtfleck folgt der Maus (--lx/--ly)
  lib/glassShape.ts          Panel-Form von Suche/Startmenü an Rust melden
  lib/bubble.ts              Übergang der Panels (Svelte-Transition, nutzt morph.ts)
  lib/morph.ts               Glas-Morph: Tropfen → Pille → Panel, Inhalt zuletzt (getestet)
  lib/glassDigits.ts         Glas-Ziffern der Musik-Modus-Uhr: SVG-Text als Maske + Lichtrand (getestet)
  lib/glassRefract.ts        Randbrechung der Glas-Uhr: Verschiebungs-Karte aus der Ziffern-Form (getestet)
  lib/glassFollow.ts         Glas folgt der Blase Bild für Bild (getestet)
  lib/glassMerge.ts          Glasformen verschmelzen (Abstandsfelder, weiches Minimum, Hals-Umriss) (getestet)
  lib/neckFlow.ts            Ablauf des Halses: verbunden → Riss → Einsaugen, Schließen rückwärts (getestet)
  lib/neckScene.ts           aktuelle Hals-Form fürs echte Glas
  lib/dockJelly.ts           Balken wackelt wie Gelee (getestet)
  lib/jarvisEvents.ts        Jarvis-Stand aus seinen Meldungen (getestet)
  lib/jarvisState.svelte.ts  gemeinsamer Jarvis-Stand (Kugel + Panel), Pegel als CSS-Variable
  lib/calendar.ts            Monatsraster, Kalenderwochen, Feiertage (getestet)
  lib/timerFormat.ts         Timer-Anzeige (getestet)
  lib/timerState.svelte.ts   gemeinsamer Timer-Stand (Kachel, Ansicht, Ablauf)
  lib/chime.ts               Glas-Gong bei Timer-Ablauf (Web Audio)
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
  src/dock_window.rs         ein Dock: Position, Region, Glas unter den Balken, Spielmodus
  src/dock_glass.rs          Glas-Fenster anlegen, Werkzeugfenster-Stil, Aufgaben im Haupt-Thread
  src/docks.rs               ein Dock pro Bildschirm, Bildschirmwechsel live
  src/webview_memory.rs      WebView2 „Speicher sparen“ für ruhende Fenster
  src/monitors.rs            Bildschirme auflisten, Arbeitsbereich-Rechnungen (getestet)
  src/icons.rs               Icon aus einer .exe lesen
  src/window_tracker.rs      laufende Apps über SetWinEventHook verfolgen
  src/app_actions.rs         starten, fokussieren, minimieren, beenden, Startmenü
  src/guard.rs               Wächterprozess + Notfall-Taste (eigener Modus von prisma.exe)
  src/taskbar.rs             Windows-Taskleiste verstecken/zurückholen
  src/appbar.rs              Dock als AppBar anmelden, Spielmodus ein/aus
  src/stay_visible.rs        Dock/Glas nach Minimieren sofort zurückholen
  src/fullscreen.rs          Vollbild-Erkennung für den Spielmodus (getestet)
  src/thumbnails.rs          DWM-Live-Miniaturen für die Fenster-Vorschau
  src/media.rs               Windows-Medienschnittstelle (SMTC) beobachten, Play/Pause/Weiter
  src/media_info.rs          Titel, Status, Position und Cover einer Wiedergabe lesen (getestet)
  src/lyrics_offset.rs       Songtext-Versatz pro Lied merken (getestet)
  src/lyrics.rs              Songtexte von lrclib.net laden (getestet; Netz-Test nur mit --ignored)
  src/media_merge.rs         Erweiterung + Windows-Medien zusammenführen, "wichtige Änderung?" (getestet)
  src/bridge.rs              lokaler WebSocket-Server für die Firefox-Erweiterung (127.0.0.1:47813)
  src/queue.rs               Warteschlange von YT Music prüfen und melden (getestet)
  src/audio_capture.rs       Musik per Loopback mithören (Musik-Modus sichtbar oder Visualizer bei laufender Musik)
  src/audio_meter.rs         Bass/Mitten/Höhen aus dem Ton (getestet)
  src/wallpaper.rs           Musikvideo-Fenster zwischen Desktop-Hintergrund und Icons einhängen
  src/glass_theme.rs         Theme ans Glas-Fenster: Acrylic an/aus, Durchsichtigkeit, Ecken
  src/theme.rs               Theme prüfen, speichern, ans Glas geben (getestet)
  src/timer.rs               Timer fürs Kontrollzentrum (getestet)
  src/panel_glass.rs         Glas hinter den Panels über dem Balken (getestet)
  src/window_glass.rs        Glas hinter Suche/Startmenü, Acrylic am Einstellungsfenster
  src/neck_glass.rs          Hals-Form der Oberfläche in Fenster-Pixel (Panel- und Balken-Glas) (getestet)
  src/hyperglass/            echtes Glas: mod.rs (Zeichen-Thread, Formen), merge.rs (Hals: Formen verschmelzen, getestet), screens.rs (eine Aufnahme pro Bildschirm), capture.rs (Bildschirm mitlesen), paint.rs (ein Fenster zeichnen), render.rs (Weichzeichner + Randbrechung, getestet), layered.rs (Bild ans Fenster)
  src/settings_window.rs     Einstellungsfenster öffnen/schließen, Schalter lesen/ändern
  src/menu_commands.rs      Befehle des Glas-Menüs: neues Fenster, Dateispeicherort öffnen
  src/commands.rs            Befehle, die die Oberfläche aufrufen darf
  src/control_commands.rs    Befehle fürs Kontrollzentrum (Lautstärke, Netz, Einstellungen öffnen)
  src/audio_volume.rs        Lautstärke gesamt + pro App (Core Audio)
  src/audio_sessions.rs      Ton-Sitzungen pro App zusammenfassen (getestet)
  src/audio_watch.rs         Gesamtlautstärke live (COM-Rückruf, Gerätewechsel)
  src/outside_click.rs       Klick außerhalb des Docks erkennen (Maus-Haken, nur solange ein Panel offen ist)
  src/search_index.rs        Apps (Startmenü, Desktop, Alle Apps) + Dateien für die Schnellsuche (getestet)
  src/jarvis.rs              Jarvis anbinden: lokale Verbindung (127.0.0.1:47814), Schlüssel, Start
  src/jarvis_protocol.rs     Nachrichten von/an Jarvis prüfen (getestet)
  src/apps_folder.rs         „Alle Apps“ von Windows: Store-Apps, Spiele, Icons (getestet)
  src/popup_window.rs        Aufklapp-Fenster (Suche, Startmenü): zeigen, verstecken, zweiter Klick schließt
  src/search_window.rs       Suchfenster + Alt+Leertaste
  src/start_commands.rs      Glas-Startmenü öffnen, Fenster schließen, Ein/Aus
  src/power.rs               Sperren, Abmelden, Neu starten, Herunterfahren
  src/tray_host.rs           eigenes Shell_TrayWnd: Tray-Icons empfangen, an Windows weiterleiten
  src/tray_data.rs           Tray-Nachrichten lesen, Icon-Liste führen (getestet)
  src/tray_promotion.rs      in Windows angeheftete Tray-Icons lesen (nur lesen, getestet)
  src/tray_click.rs          Klick auf ein Tray-Icon an das Programm geben
  src/shortcut.rs            Verknüpfungen auslesen (Icon-Quelle, getestet)
  src/search_commands.rs     Befehle der Schnellsuche, Websuche (getestet)
  src/wifi.rs                WLAN-Netze suchen/verbinden (getestet)
  src/bluetooth.rs           Bluetooth-Geräte auflisten/koppeln (getestet)
  src/network.rs             WLAN/Kabel/Internet, WLAN-/Bluetooth-Funk (getestet)
  tauri.conf.json            Fenster- und Build-Einstellungen
extension/firefox/           Firefox-Erweiterung für YT Music (README.md: wie man sie lädt). Reine Logik, getestet in src/lib/*.test.ts:
                             videoMatch.js (passendes Musikvideo), ytLyrics.js (Songtext mit Zeitstempeln), queue.js (Warteschlange), songTime.js (Zeit pro Lied)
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
- **Keine Dauerschleifen / kein Polling**: Windows-Ereignisse nutzen (z. B. `SetWinEventHook`). Ziel im Leerlauf: unter 1 % CPU, RAM bis 250–300 MB ist okay (vom Nutzer so freigegeben).
- **`unsafe`** nur in den Windows-Modulen, kurz halten und mit einem `// SAFETY:`-Kommentar begründen.
- **Reine Logik testen** (Einstellungen, Vergrößerung, Fenster-Filter) mit Unit-Tests.
- Variablen und Funktionen auf Englisch, Kommentare und Commit-Nachrichten auf Deutsch.
- Keine Telemetrie, keine Netzwerkzugriffe ohne klaren Grund.
- Nach jedem funktionierenden Teil: testen, dann Git-Commit mit klarer Nachricht.
