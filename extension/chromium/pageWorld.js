// Prisma-Brücke (nur Chrome/Edge/Opera/Brave): läuft in der Welt der Seite ("MAIN") und
// beantwortet die Anfragen von pageAccess.js. Ruft nur feste Player-Funktionen auf und
// gibt nur einfache Kopien zurück – nichts geht an Dritte.
"use strict";

(() => {
  const PLAYER_METHODS = ["getCurrentTime", "getDuration", "getVideoData", "seekTo"];
  const QUEUE_FIELDS = ["videoId", "title", "shortBylineText", "longBylineText", "thumbnail"];

  function answer(op, args) {
    if (op === "player") {
      const [method, params] = args;
      const player = document.getElementById("movie_player");
      const fn = player?.[method];
      if (!PLAYER_METHODS.includes(method) || typeof fn !== "function") return { ok: false };
      return { ok: true, value: fn.apply(player, Array.isArray(params) ? params : []) ?? null };
    }
    if (op === "queueItem") {
      const data = document.querySelector("[data-prisma-target]")?.data;
      if (!data) return { ok: true, value: null };
      return { ok: true, value: Object.fromEntries(QUEUE_FIELDS.map((key) => [key, data[key] ?? null])) };
    }
    if (op === "config") return { ok: true, value: window.ytcfg?.get?.(String(args[0])) ?? null };
    return { ok: false };
  }

  document.addEventListener("prisma-call", (event) => {
    const host = event.target;
    if (!(host instanceof Element) || host.id !== "prisma-bridge") return;
    let result;
    try {
      const { op, args } = JSON.parse(host.getAttribute("data-call") || "{}");
      result = answer(op, Array.isArray(args) ? args : []);
    } catch (err) {
      result = { error: String(err) };
    }
    host.setAttribute("data-result", JSON.stringify(result));
  });
})();
