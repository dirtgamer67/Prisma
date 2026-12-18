// Prisma-Brücke: die nächsten Lieder aus der Warteschlange von YT Music.
// Reine Logik ohne Browser-Zugriff – getestet in src/lib/queue.test.ts.
// @ts-nocheck – die Erweiterung ist bewusst einfaches JavaScript ohne Typen.
"use strict";

(() => {
  /** So viele Lieder zeigt der Musik-Modus (laufendes + nächste). */
  const SHOWN = 8;

  const joinRuns = (text) => (text?.runs || []).map((r) => r.text).join("");

  /** Daten eines Eintrags → { videoId, title, artist, thumbnail, current } oder null. */
  function toItem(data, current) {
    if (!data?.videoId) return null;
    const thumbs = Array.from(data.thumbnail?.thumbnails || []);
    const thumb = thumbs.find((t) => t.width >= 100) || thumbs[thumbs.length - 1];
    return {
      videoId: String(data.videoId),
      title: joinRuns(data.title),
      artist: joinRuns(data.shortBylineText) || joinRuns(data.longBylineText).split("•")[0].trim(),
      thumbnail: thumb?.url ? String(thumb.url) : null,
      current: Boolean(current),
    };
  }

  /**
   * entries: [{ group, selected, data }] in der Reihenfolge der Seite. `group` fasst
   * Song- und Video-Fassung desselben Lieds zusammen (es zählt die gewählte).
   * `playingId`: Video-ID, die der Player wirklich spielt. Sie gewinnt über das
   * `selected`-Attribut der Seite – das bleibt beim Weiterschalten manchmal am alten Eintrag hängen.
   * → Lieder ab dem laufenden, höchstens `max`.
   */
  function upcoming(entries, max = SHOWN, playingId = null) {
    if (playingId && entries.some((entry) => entry.data?.videoId === playingId)) {
      entries = entries.map((entry) => ({ ...entry, selected: entry.data?.videoId === playingId }));
    }
    const groups = new Map();
    for (const entry of entries) {
      const known = groups.get(entry.group);
      if (!known || (entry.selected && !known.selected)) groups.set(entry.group, entry);
    }
    const list = [...groups.values()];
    const start = Math.max(0, list.findIndex((entry) => entry.selected));
    return list
      .slice(start, start + max)
      .map((entry) => toItem(entry.data, entry.selected))
      .filter(Boolean);
  }

  globalThis.PrismaQueue = { upcoming };
})();
