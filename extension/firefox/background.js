// Prisma-Brücke, Teil 2: hält die Verbindung zum Dock (ws://127.0.0.1).
// Verbindet sich nur, solange ein YT-Music-Tab offen ist.
"use strict";

const DOCK_URL = "ws://127.0.0.1:47813"; // gleicher Port wie src-tauri/src/bridge.rs
const MAX_RETRY_MS = 10_000;

const tabs = new Set();
let leader = null; // das Tab, dessen Musik gerade zählt
let socket = null;
let retryMs = 1000;
let retryTimer = null;
// Zuletzt gemeldeter Stand und Songtext: nach einem Neustart des Docks sofort nachliefern.
let lastState = null;
let lastLyrics = null;
let lastQueue = null;

function ensureSocket() {
  if (socket || tabs.size === 0) return;
  socket = new WebSocket(DOCK_URL);
  socket.onopen = () => {
    retryMs = 1000;
    if (lastLyrics) sendToDock(lastLyrics);
    if (lastQueue) sendToDock(lastQueue);
    if (lastState) sendToDock(lastState);
  };
  socket.onmessage = (event) => {
    let message;
    try {
      message = JSON.parse(event.data);
    } catch {
      return;
    }
    if (message.type === "control" && leader) leader.postMessage(message);
  };
  socket.onclose = () => {
    socket = null;
    if (tabs.size === 0) return;
    // Dock läuft nicht (oder startet neu): später nochmal, immer seltener.
    clearTimeout(retryTimer);
    retryTimer = setTimeout(ensureSocket, retryMs);
    retryMs = Math.min(retryMs * 2, MAX_RETRY_MS);
  };
}

function sendToDock(message) {
  if (socket && socket.readyState === WebSocket.OPEN) socket.send(JSON.stringify(message));
}

(globalThis.browser ?? chrome).runtime.onConnect.addListener((port) => {
  if (port.name !== "ytmusic") return;
  tabs.add(port);
  ensureSocket();
  port.onMessage.addListener((message) => {
    // Das zuletzt spielende Tab führt; andere Tabs werden ignoriert.
    if (!leader || (message.type === "state" && !message.paused)) leader = port;
    if (port !== leader) return;
    if (message.type === "lyrics") lastLyrics = message;
    else if (message.type === "queue") lastQueue = message;
    else lastState = message.type === "state" ? message : null;
    sendToDock(message);
  });
  port.onDisconnect.addListener(() => {
    tabs.delete(port);
    if (leader === port) {
      leader = null;
      lastState = null;
      lastQueue = null;
      sendToDock({ type: "gone" });
    }
    if (tabs.size === 0 && socket) socket.close();
  });
});
