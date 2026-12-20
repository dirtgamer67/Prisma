// Prisma-Brücke: Zugriff auf Objekte der YT-Music-Seite (Player, Warteschlange, Einstellungen) –
// gleich für Firefox und Chrome/Edge/Opera/Brave. content.js benutzt nur diese Funktionen.
//
// Firefox: Inhaltsskripte sehen die Seite über `wrappedJSObject`.
// Chromium: Inhaltsskripte laufen getrennt von der Seite; pageWorld.js (Welt "MAIN", nur in der
// Chromium-Fassung) beantwortet Anfragen. Beide Welten teilen sich das DOM: Anfrage als Attribut
// an einem eigenen Element, Ereignis auslösen (läuft synchron), Antwort aus dem Attribut lesen.
// @ts-nocheck – die Erweiterung ist bewusst einfaches JavaScript ohne Typen.
"use strict";

(() => {
  /** Nur diese Player-Funktionen werden aufgerufen. */
  const PLAYER_METHODS = ["getCurrentTime", "getDuration", "getVideoData", "seekTo"];
  const QUEUE_FIELDS = ["videoId", "title", "shortBylineText", "longBylineText", "thumbnail"];
  const firefox = typeof document.documentElement.wrappedJSObject !== "undefined";

  /** Eigene Kopie (Objekte der Seite dürfen keine Funktionen der Erweiterung aufrufen). */
  const copy = (value) => (value === undefined ? null : JSON.parse(JSON.stringify(value)));
  const pick = (data) => Object.fromEntries(QUEUE_FIELDS.map((key) => [key, data[key] ?? null]));

  // --- Chromium: Anfrage an pageWorld.js ---
  const HOST_ID = "prisma-bridge";
  function host() {
    let el = document.getElementById(HOST_ID);
    if (!el) {
      el = document.createElement("prisma-bridge");
      el.id = HOST_ID;
      el.hidden = true;
      document.documentElement.appendChild(el); // außerhalb von <body>: stört die Seite nicht
    }
    return el;
  }
  /** `undefined` = nicht verfügbar (pageWorld fehlt oder Funktion gibt es nicht). */
  function ask(op, args) {
    const el = host();
    el.setAttribute("data-call", JSON.stringify({ op, args }));
    el.removeAttribute("data-result");
    el.dispatchEvent(new CustomEvent("prisma-call", { bubbles: true }));
    const raw = el.getAttribute("data-result");
    if (!raw) return undefined;
    const answer = JSON.parse(raw);
    if (answer.error) throw new Error(answer.error);
    return answer.ok ? answer.value : undefined;
  }

  // --- Firefox: direkt über wrappedJSObject ---
  // Wichtig: die Funktion direkt mit einzelnen Werten aufrufen (`player[method](...args)`), nie
  // `fn.apply(player, args)` – dann müsste die Seite das Array der Erweiterung lesen („Permission denied“).
  // Ergebnis-Objekte mit dem JSON der Seite kopieren (Objekte der Seite, siehe CLAUDE.md).
  function playerFirefox(method, args) {
    const player = document.getElementById("movie_player")?.wrappedJSObject;
    if (typeof player?.[method] !== "function") return undefined;
    const result = player[method](...args);
    if (result === undefined || result === null) return null;
    if (typeof result !== "object") return result;
    return JSON.parse(window.wrappedJSObject.JSON.stringify(result));
  }

  globalThis.PrismaPage = {
    /** Player-Funktion aufrufen. Ergebnis als Kopie (`null` bei „nichts“), `undefined` = gibt es nicht. */
    player(method, ...args) {
      if (!PLAYER_METHODS.includes(method)) throw new Error(`Player-Funktion ${method} nicht erlaubt`);
      return firefox ? playerFirefox(method, args) : ask("player", [method, args]);
    },
    /** Daten eines Warteschlangen-Eintrags (ytmusic-player-queue-item) als Kopie, sonst `null`. */
    queueItem(el) {
      if (firefox) {
        const data = el.wrappedJSObject?.data ?? el.data;
        return data ? copy(pick(data)) : null;
      }
      el.setAttribute("data-prisma-target", "");
      try {
        return ask("queueItem", []) ?? null;
      } finally {
        el.removeAttribute("data-prisma-target");
      }
    },
    /** Einstellung der Seite (ytcfg), z. B. INNERTUBE_CLIENT_VERSION. */
    config(key) {
      if (firefox) return copy(window.wrappedJSObject.ytcfg?.get?.(key) ?? null);
      return ask("config", [key]) ?? null;
    },
    /** Anfrage wie von der Seite selbst (gleiche Herkunft, Anmeldung der Seite). */
    fetch(url, init) {
      return firefox ? content.fetch(url, init) : fetch(url, init);
    },
  };
})();
