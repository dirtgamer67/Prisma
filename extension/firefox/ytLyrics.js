// Prisma-Brücke: Songtext aus der Antwort von YT Music lesen.
// Die Handy-App-Schnittstelle liefert pro Zeile Anfang/Ende in ms (meist von Musixmatch) –
// genau passend zur Audiospur, die YT Music gerade spielt. Daraus wird LRC-Text.
// Reine Logik ohne Browser-Zugriff – getestet in src/lib/ytLyrics.test.ts.
// @ts-nocheck – die Erweiterung ist bewusst einfaches JavaScript ohne Typen.
"use strict";

(() => {
  /** Alle Werte zu `key`, egal wie tief sie in der Antwort stecken. */
  function findAll(obj, key, out = []) {
    if (obj && typeof obj === "object") {
      for (const [k, v] of Object.entries(obj)) {
        if (k === key) out.push(v);
        findAll(v, key, out);
      }
    }
    return out;
  }

  /** 83450 → "01:23.45" */
  function lrcTime(ms) {
    const total = Math.max(0, Math.round(Number(ms) / 10)); // Hundertstel
    const minutes = Math.floor(total / 6000);
    const seconds = Math.floor((total % 6000) / 100);
    const hundredths = total % 100;
    const pad = (n) => String(n).padStart(2, "0");
    return `${pad(minutes)}:${pad(seconds)}.${pad(hundredths)}`;
  }

  /** "Quelle: Musixmatch" kommt mal als Text, mal als { runs: [...] }. */
  function sourceText(value) {
    if (typeof value === "string") return value;
    return (value?.runs || []).map((r) => r.text).join("") || null;
  }

  /**
   * Songtext aus einer browse-Antwort (Handy-App-Client).
   * → { synced: LRC-Text oder null, plain: Text oder null, source: "Musixmatch" … }
   */
  function readTimedLyrics(page) {
    const lines = findAll(page, "timedLyricsData")[0];
    if (!Array.isArray(lines) || lines.length === 0) return null;
    const timed = lines.every((line) => line?.cueRange?.startTimeMilliseconds != null);
    const text = (line) => String(line?.lyricLine ?? "").trim();
    const plain = lines.map(text).join("\n").trim() || null;
    const synced = timed
      ? lines.map((line) => `[${lrcTime(line.cueRange.startTimeMilliseconds)}]${text(line)}`).join("\n")
      : null;
    const source = (sourceText(findAll(page, "sourceMessage")[0]) || "").replace(/^[^:]*:\s*/, "") || null;
    return { synced, plain, source };
  }

  globalThis.PrismaYtLyrics = { findAll, lrcTime, readTimedLyrics };
})();
