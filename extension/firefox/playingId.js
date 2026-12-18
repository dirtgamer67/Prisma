// @ts-nocheck – die Erweiterung ist bewusst einfaches JavaScript ohne Typen.
// Welches YouTube-Video läuft gerade? Die Adresszeile (?v=…) reicht nicht: Wer in YT Music
// herumstöbert, während unten weitergespielt wird, hat dort keine ID mehr – dann fehlten
// der genaue Songtext (Zeitstempel) und das Musikvideo. Reine Logik, getestet in
// src/lib/playingId.test.ts; content.js sammelt die Kandidaten.
(() => {
  const VIDEO_ID = /^[A-Za-z0-9_-]{11}$/;

  /**
   * Erste gültige ID in dieser Reihenfolge: Player von YT Music (was wirklich spielt),
   * markierter Eintrag der Warteschlange, Adresszeile.
   */
  function pick({ player = null, queue = null, url = null } = {}) {
    for (const id of [player, queue, url]) {
      if (typeof id === "string" && VIDEO_ID.test(id)) return id;
    }
    return null;
  }

  globalThis.PrismaPlayingId = { pick };
})();
