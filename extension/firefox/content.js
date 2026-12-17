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
let stopped = false;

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
    return;
  }
  reportedGone = false;
  send({
    type: "state",
    ...meta,
    videoId: new URLSearchParams(location.search).get("v"),
    // Position und Uhrzeit im selben Moment messen – das Dock rechnet damit weiter.
    positionMs: video.currentTime * 1000,
    durationMs: Number.isFinite(video.duration) ? video.duration * 1000 : null,
    paused: video.paused || video.ended,
    sentAtMs: Date.now(),
  });
}

/** Sofort melden und den nächsten Takt planen. */
function tick() {
  clearTimeout(timer);
  report();
  if (stopped) return;
  const video = player();
  timer = setTimeout(tick, video && !video.paused ? PLAYING_INTERVAL_MS : PAUSED_INTERVAL_MS);
}

/** Befehle vom Dock: Play/Pause, weiter, zurück – über die Knöpfe von YT Music. */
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
  }
}

// Medien-Ereignisse steigen nicht auf – deshalb in der Capture-Phase am Dokument lauschen.
for (const name of MEDIA_EVENTS) document.addEventListener(name, tick, true);
window.addEventListener("pagehide", () => port && port.postMessage({ type: "gone" }));
tick();
