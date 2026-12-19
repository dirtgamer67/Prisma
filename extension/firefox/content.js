// Prisma-Brücke, Teil 1: läuft auf music.youtube.com.
// Liest den Player aus und gibt den Stand an background.js weiter
// (nur der Hintergrund darf sich mit dem Dock verbinden).
"use strict";

const PLAYING_INTERVAL_MS = 250; // 4× pro Sekunde, solange Musik läuft
const PAUSED_INTERVAL_MS = 1000; // Lebenszeichen bei Pause
const MEDIA_EVENTS = ["play", "pause", "seeked", "ratechange", "loadedmetadata", "ended", "emptied"];

let port = null;
let timer = null;
let reportedGone = false;
let extrasVideoId = null; // Lied, für das Songtext und Musikvideo gerade gesucht werden
const musicVideos = new Map(); // Lied-ID → Musikvideo-ID oder null (gemerkt, spart Suchen)
let nextSongId = null; // nächstes Lied der Warteschlange (sein Video lädt das Dock vor)
let nextLookup = null; // Lied, dessen Musikvideo gerade im Voraus gesucht wird
const MAX_REMEMBERED = 200;
let stopped = false;
let lastQueueKey = ""; // zuletzt gemeldete Warteschlange (nur Änderungen schicken)
let lastQueueCheck = 0;
const QUEUE_CHECK_MS = 1000;

function connect() {
  port = browser.runtime.connect({ name: "ytmusic" });
  port.onMessage.addListener(onCommand);
  port.onDisconnect.addListener(() => (port = null));
}

function send(message) {
  try {
    if (!port) connect();
    port.postMessage(message);
  } catch (err) {
    // Erweiterung wurde neu geladen: dieses alte Skript hört auf.
    stopped = true;
    clearTimeout(timer);
    for (const name of MEDIA_EVENTS) document.removeEventListener(name, tick, true);
    console.warn("Prisma-Brücke beendet:", err);
  }
}

function player() {
  return document.querySelector("video");
}

/** Player-Objekt der Seite (Funktionen aufrufen ist erlaubt; nur Zahlen/Strings herauslesen). */
function pagePlayer() {
  return document.getElementById("movie_player")?.wrappedJSObject ?? null;
}

/** Position/Länge des laufenden Lieds – auch bei lückenloser Wiedergabe (siehe songTime.js). */
function songTime(video) {
  let playerPosition = null;
  let playerDuration = null;
  try {
    const page = pagePlayer();
    playerPosition = page?.getCurrentTime?.();
    playerDuration = page?.getDuration?.();
  } catch (err) {
    console.warn("Prisma-Brücke: Zeit vom Player nicht gelesen", err);
  }
  return PrismaSongTime.pick({ playerPosition, playerDuration, videoPosition: video.currentTime, videoDuration: video.duration });
}

/** Titel, Interpret, Album: zuerst aus der Media-Session, sonst aus der Player-Leiste. */
function metadata() {
  const meta = navigator.mediaSession && navigator.mediaSession.metadata;
  if (meta && meta.title) {
    return { title: meta.title, artist: meta.artist || "", album: meta.album || "" };
  }
  const bar = document.querySelector("ytmusic-player-bar");
  const title = bar?.querySelector(".title")?.textContent?.trim() || "";
  const byline = (bar?.querySelector(".byline")?.textContent || "").split("•");
  return { title, artist: (byline[0] || "").trim(), album: (byline[1] || "").trim() };
}

function report() {
  const video = player();
  const meta = metadata();
  if (!video || !meta.title || !video.currentSrc) {
    if (!reportedGone) send({ type: "gone" });
    reportedGone = true;
    lastQueueKey = ""; // nach „gone“ hat das Dock keine Warteschlange mehr
    return;
  }
  reportedGone = false;
  const videoId = playingVideoId();
  if (videoId && videoId !== extrasVideoId) {
    extrasVideoId = videoId;
    lookUpExtras(videoId);
  }
  const bar = document.querySelector("ytmusic-player-bar");
  send({
    type: "state",
    ...meta,
    // Zufallsmix/Wiederholen stehen als Attribute an der Player-Leiste.
    shuffle: bar ? bar.hasAttribute("shuffle-on") : null,
    repeat: bar?.getAttribute("repeat-mode") ?? null,
    videoId,
    musicVideoId: musicVideos.get(videoId) ?? null,
    nextMusicVideoId: (nextSongId && musicVideos.get(nextSongId)) ?? null,
    // Position und Uhrzeit im selben Moment messen – das Dock rechnet damit weiter.
    ...songTime(video),
    paused: video.paused || video.ended,
    sentAtMs: Date.now(),
  });
  try {
    reportQueue();
  } catch (err) {
    console.warn("Prisma-Brücke: Warteschlange nicht gelesen", err);
  }
  lookUpNextVideo();
}

/** Musikvideo des nächsten Lieds schon jetzt suchen – erst wenn das laufende fertig gesucht ist. */
function lookUpNextVideo() {
  const id = nextSongId;
  if (!id || nextLookup || musicVideos.has(id) || !musicVideos.has(extrasVideoId)) return;
  nextLookup = id;
  youtubeApi("next", { videoId: id, isAudioOnly: true })
    .then((next) => findMusicVideo(id, next))
    .catch((err) => console.warn("Prisma-Brücke: nächstes Musikvideo nicht gesucht", err))
    .finally(() => {
      // Auch bei Fehlern merken („keins“) – sonst wird jede Viertelsekunde neu gefragt.
      if (!musicVideos.has(id)) musicVideos.set(id, null);
      nextLookup = null;
    });
}

/** Spulen im laufenden Lied: über den Player (Sekunden pro Lied), sonst direkt am <video>. */
function seek(video, seconds) {
  try {
    const page = pagePlayer();
    if (typeof page?.seekTo === "function") {
      page.seekTo(seconds, true);
      return;
    }
  } catch (err) {
    console.warn("Prisma-Brücke: Spulen über den Player nicht möglich", err);
  }
  if (video) video.currentTime = seconds;
}

/** ID des laufenden Videos – auch wenn die Adresszeile keine mehr hat (siehe playingId.js). */
function playingVideoId() {
  let fromPlayer = null;
  // Während Werbung meldet der Player die ID der Werbung – dann nur Warteschlange/Adresse.
  const ad = document.querySelector("ytmusic-player-bar")?.hasAttribute("is-advertisement");
  if (!ad) try {
    // Player-Funktion der Seite aufrufen ist erlaubt; nur einen String herauslesen.
    const data = document.getElementById("movie_player")?.wrappedJSObject?.getVideoData?.();
    fromPlayer = typeof data?.video_id === "string" ? data.video_id : null;
  } catch (err) {
    console.warn("Prisma-Brücke: Video-ID vom Player nicht gelesen", err);
  }
  let fromQueue = null;
  try {
    const selected = document.querySelector("ytmusic-player-queue-item[selected]");
    fromQueue = selected ? (queueData(selected)?.videoId ?? null) : null;
  } catch (err) {
    console.warn("Prisma-Brücke: Video-ID aus der Warteschlange nicht gelesen", err);
  }
  return globalThis.PrismaPlayingId.pick({
    player: fromPlayer,
    queue: fromQueue,
    url: new URLSearchParams(location.search).get("v"),
  });
}

/**
 * Daten eines Warteschlangen-Eintrags als eigene Kopie. Wichtig: Objekte der Seite
 * (wrappedJSObject) dürfen keine Funktionen der Erweiterung aufrufen – schon
 * `runs.map(...)` wirft in Firefox „Permission denied“. JSON macht eine saubere Kopie.
 */
function queueData(el) {
  const data = el.wrappedJSObject?.data ?? el.data;
  if (!data) return null;
  const { videoId, title, shortBylineText, longBylineText, thumbnail } = data;
  return JSON.parse(JSON.stringify({ videoId, title, shortBylineText, longBylineText, thumbnail }));
}

/** Warteschlange ab dem laufenden Lied – höchstens 1×/s nachsehen, nur Änderungen senden. */
function reportQueue() {
  const now = Date.now();
  if (now - lastQueueCheck < QUEUE_CHECK_MS) return;
  lastQueueCheck = now;
  const entries = [...document.querySelectorAll("ytmusic-player-queue-item")].map((el) => ({
    group: el.closest("ytmusic-playlist-panel-video-wrapper-renderer") || el,
    selected: el.hasAttribute("selected"),
    data: queueData(el),
  }));
  const items = PrismaQueue.upcoming(entries, undefined, playingVideoId());
  nextSongId = items[0]?.current ? (items[1]?.videoId ?? null) : null;
  const key = JSON.stringify(items);
  if (key === lastQueueKey) return;
  lastQueueKey = key;
  send({ type: "queue", items });
}

// --- Songtext (Plan B) und Musikvideo: YT Music selbst fragen, wie die Seite es auch tut ---
const MAX_LYRICS_CHARS = 15000; // bleibt sicher unter der 64-KB-Grenze des Docks
const VIDEO_SEARCH = "EgWKAQIQAWoQEAMQBBAJEAoQBRAREBAQFQ%3D%3D"; // Suchfilter „Videos“
const AUDIO_ONLY = "MUSIC_VIDEO_TYPE_ATV"; // reines Lied mit Standbild

/** Alle Werte zu einem Schlüssel irgendwo in einer verschachtelten Antwort. */
function findAll(value, key, out = []) {
  if (value && typeof value === "object") {
    for (const [k, v] of Object.entries(value)) {
      if (k === key) out.push(v);
      findAll(v, key, out);
    }
  }
  return out;
}

/** Wie die Handy-App fragen: nur sie bekommt Songtexte mit Zeitstempeln pro Zeile. */
const APP_CLIENT = { clientName: "ANDROID_MUSIC", clientVersion: "7.27.52", androidSdkVersion: 34 };

async function youtubeApi(endpoint, body, asClient = null) {
  const ytcfg = window.wrappedJSObject.ytcfg; // Einstellungen der Seite (Client-Version)
  const client = {
    clientName: ytcfg.get("INNERTUBE_CLIENT_NAME"),
    clientVersion: ytcfg.get("INNERTUBE_CLIENT_VERSION"),
    hl: ytcfg.get("HL"),
    gl: ytcfg.get("GL"),
    ...asClient,
  };
  // content.fetch = Anfrage wie von der Seite selbst (gleiche Herkunft).
  const response = await content.fetch(`https://music.youtube.com/youtubei/v1/${endpoint}?prettyPrint=false`, {
    method: "POST",
    headers: { "Content-Type": "application/json" },
    body: JSON.stringify({ context: { client }, ...body }),
  });
  if (!response.ok) throw new Error(`${endpoint}: HTTP ${response.status}`);
  return response.json();
}

const joinRuns = (text) => (text?.runs || []).map((r) => r.text).join("");

/** Eine Anfrage pro Lied: daraus Songtext und Musikvideo. */
async function lookUpExtras(videoId) {
  let next = null;
  try {
    next = await youtubeApi("next", { videoId, isAudioOnly: true });
  } catch (err) {
    console.warn("Prisma-Brücke: Lied-Infos von YT Music nicht geladen", err);
  }
  await Promise.all([sendLyrics(videoId, next), findMusicVideo(videoId, next)]);
}

async function sendLyrics(videoId, next) {
  let found = null;
  try {
    const tab = findAll(next, "tabRenderer").find(
      (t) => !t.unselectable && t.endpoint?.browseEndpoint?.browseId?.startsWith("MPLYt"),
    );
    if (tab) found = await loadLyrics(tab.endpoint.browseEndpoint.browseId);
  } catch (err) {
    console.warn("Prisma-Brücke: Songtext von YT Music nicht geladen", err);
  }
  // Auch „nichts gefunden“ melden – sonst wartet das Dock vergeblich.
  if (extrasVideoId === videoId) {
    const cut = (text) => (text ? text.slice(0, MAX_LYRICS_CHARS) : null);
    send({ type: "lyrics", videoId, text: cut(found?.plain), synced: cut(found?.synced), source: found?.source ?? null });
  }
}

/** Erst wie die Handy-App (Zeitstempel), sonst der Text der Webseite. */
async function loadLyrics(browseId) {
  try {
    const timed = PrismaYtLyrics.readTimedLyrics(await youtubeApi("browse", { browseId }, APP_CLIENT));
    if (timed) return timed;
  } catch (err) {
    console.warn("Prisma-Brücke: Songtext mit Zeitstempeln nicht geladen", err);
  }
  const page = await youtubeApi("browse", { browseId });
  const runs = findAll(page, "description").map((d) => (d.runs || []).map((r) => r.text).join(""));
  const plain = runs.find((t) => t.trim()) || null;
  return plain && { plain, synced: null, source: null };
}

async function findMusicVideo(videoId, next) {
  if (!next || musicVideos.has(videoId)) return;
  try {
    const found = await musicVideoFor(videoId, next);
    if (musicVideos.size >= MAX_REMEMBERED) musicVideos.delete(musicVideos.keys().next().value);
    musicVideos.set(videoId, found);
  } catch (err) {
    console.warn("Prisma-Brücke: Musikvideo-Suche fehlgeschlagen", err);
    return;
  }
  if (extrasVideoId === videoId) report(); // gleich melden, nicht erst beim nächsten Takt
}

/** 1. läuft schon ein Video? 2. Song/Video-Umschalter? 3. Suche nach „Interpret Titel“. */
async function musicVideoFor(videoId, next) {
  const { mainArtist, cleanTitle, parseLength, pickMusicVideo } = PrismaVideoMatch;
  const current = findAll(next, "playlistPanelVideoRenderer").find((item) => item.videoId === videoId);
  const type = findAll(current?.navigationEndpoint, "musicVideoType")[0];
  if (type && type !== AUDIO_ONLY) return videoId;

  const wrapper = findAll(next, "playlistPanelVideoWrapperRenderer").find(
    (w) => w.primaryRenderer?.playlistPanelVideoRenderer?.videoId === videoId,
  );
  const counterpart = wrapper?.counterpart?.[0]?.counterpartRenderer?.playlistPanelVideoRenderer?.videoId;
  if (counterpart) return counterpart;
  if (!current) return null;

  const track = {
    title: joinRuns(current.title),
    artist: joinRuns(current.shortBylineText) || joinRuns(current.longBylineText).split("•")[0].trim(),
    durationMs: parseLength(joinRuns(current.lengthText)),
  };
  const results = await youtubeApi("search", { query: `${mainArtist(track.artist)} ${cleanTitle(track.title)}`, params: VIDEO_SEARCH });
  const candidates = findAll(results, "musicResponsiveListItemRenderer").slice(0, 5).map((item) => {
    const columns = findAll(item, "musicResponsiveListItemFlexColumnRenderer").map((c) => joinRuns(c.text));
    const byline = columns.slice(1).join(" • ");
    return {
      id: findAll(item, "videoId")[0],
      type: findAll(item, "musicVideoType")[0],
      title: columns[0] || "",
      byline,
      durationMs: parseLength(byline.split("•").pop()),
    };
  });
  return pickMusicVideo(track, candidates);
}

/** Sofort melden und den nächsten Takt planen. */
function tick() {
  clearTimeout(timer);
  // Ein Fehler beim Melden darf nie den Takt beenden – sonst verstummt die Erweiterung
  // und das Dock hält ihren Stand nach 3 s für veraltet (Video verschwindet).
  try {
    report();
  } catch (err) {
    console.warn("Prisma-Brücke: Melden fehlgeschlagen", err);
  }
  if (stopped) return;
  const video = player();
  timer = setTimeout(tick, video && !video.paused ? PLAYING_INTERVAL_MS : PAUSED_INTERVAL_MS);
}

/** Befehle vom Dock: Play/Pause, weiter, zurück, Zufall, Wiederholen (Knöpfe von YT Music), Spulen. */
function onCommand(message) {
  if (!message || message.type !== "control") return;
  const button = (name) => document.querySelector(`ytmusic-player-bar .${name}, ytmusic-player-bar #${name}`);
  const video = player();
  switch (message.action) {
    case "toggle": {
      const playPause = button("play-pause-button");
      if (playPause) playPause.click();
      else if (video) video.paused ? video.play() : video.pause();
      break;
    }
    case "next":
      button("next-button")?.click();
      break;
    case "previous":
      button("previous-button")?.click();
      break;
    case "shuffle":
      button("shuffle")?.click();
      break;
    case "seek":
      if (Number.isFinite(message.positionMs)) seek(video, Math.max(0, message.positionMs / 1000));
      break;
    case "repeat":
      button("repeat")?.click(); // schaltet weiter: aus → alle → eins → aus
      break;
  }
  setTimeout(tick, 150); // neuen Zustand (z. B. Wiederholen) gleich melden
}

// Medien-Ereignisse steigen nicht auf – deshalb in der Capture-Phase am Dokument lauschen.
for (const name of MEDIA_EVENTS) document.addEventListener(name, tick, true);
window.addEventListener("pagehide", () => port && port.postMessage({ type: "gone" }));
tick();
