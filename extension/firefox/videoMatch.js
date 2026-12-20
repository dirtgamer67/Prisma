// Prisma-Brücke: Welches Suchergebnis ist das Musikvideo zum laufenden Lied?
// Reine Logik ohne Browser-Zugriff – wird auch von den Tests der Oberfläche geprüft
// (src/lib/videoMatch.test.ts).
// @ts-nocheck – die Erweiterung ist bewusst einfaches JavaScript ohne Typen.
"use strict";

(() => {
  /**
   * Längenunterschied, ab dem ein offizielles Video mit passendem Titel nicht mehr zum Lied passt
   * (andere Fassung). Musikvideos haben oft 15–30 s Intro/Abspann (z. B. SAWTOWNE „M@GICAL CURE!“: +17 s).
   */
  const MAX_LENGTH_DIFF_MS = 30000;
  /** Ohne passenden Titel (z. B. japanischer Videotitel) nur bei fast gleicher Länge. */
  const SAME_LENGTH_MS = 3000;
  /** Von YouTube als Nutzer-Video eingestuft (Fans, Cover – aber manchmal auch das Label). */
  const UNOFFICIAL = "MUSIC_VIDEO_TYPE_UGC";
  const PODCAST = "MUSIC_VIDEO_TYPE_PODCAST_EPISODE";
  /** Ein Nutzer-Video mit genau gleichem Titel gilt ab so vielen Aufrufen als das echte. */
  const POPULAR_VIEWS = 1_000_000;
  /** Andere Fassungen und Fan-Werke – auch in Klammern ein klares Nein. */
  const NOT_ORIGINAL =
    /cover|歌ってみた|踊ってみた|弾いてみた|remix|nightcore|sped ?up|slowed|karaoke|instrumental|off ?vocal|8bit|耳コピ|fanmade|reaction/i;

  /** Für Vergleiche: klein, Breitzeichen vereinheitlicht, ohne Leer- und Satzzeichen. */
  function normalize(text) {
    return String(text || "")
      .normalize("NFKC")
      .toLowerCase()
      .replace(/[\s\p{P}\p{S}]+/gu, "");
  }

  /** Alle Interpreten aus "A und B", "A & B", "A, B", "A feat. B" … */
  function artists(artist) {
    return String(artist || "")
      .split(/\s*(?:,|&|\bund\b|\band\b|\bx\b|\bfeat\.?|\bft\.?)\s*/i)
      .filter(Boolean);
  }

  /** Erster Interpret – für die Suchanfrage. */
  function mainArtist(artist) {
    return artists(artist)[0] ?? "";
  }

  /** "18 Mio. Aufrufe" / "2,3 Mrd." / "1.2M views" → Anzahl, sonst 0. */
  function parseViews(byline) {
    const match = /(\d+(?:[.,]\d+)?)\s*(Mio|Mrd|M|B)\b/i.exec(String(byline || ""));
    if (!match) return 0;
    const factor = /^(mrd|b)$/i.test(match[2]) ? 1e9 : 1e6;
    return Number(match[1].replace(",", ".")) * factor;
  }

  /** Titel ohne Zusätze in Klammern: "Lied (feat. X)" → "Lied". */
  function cleanTitle(title) {
    return String(title || "")
      .replace(/\s*[([（【［][^)\]）】］]*[)\]）】］]/g, "")
      .trim();
  }

  /** Woran man das Lied im Videotitel erkennt: ganzer Titel oder ein Teil von "A - B". */
  function titleKeys(title) {
    const clean = cleanTitle(title);
    return [clean, ...clean.split(/\s+[-–—]\s+/)].map(normalize).filter((key) => key.length >= 2);
  }

  /** "3:34" oder "1:02:03" → Millisekunden, sonst null. */
  function parseLength(text) {
    const match = /^\s*(?:(\d+):)?(\d{1,2}):(\d{2})\s*$/.exec(String(text || ""));
    if (!match) return null;
    const [, hours, minutes, seconds] = match;
    return ((Number(hours || 0) * 60 + Number(minutes)) * 60 + Number(seconds)) * 1000;
  }

  /**
   * Welches Suchergebnis ist das Musikvideo? Der Reihe nach:
   * 1. offiziell, Kanal = einer der Interpreten, Titel enthält das Lied, Länge ±30 s;
   * 2. genau gleicher Titel und Länge ±3 s – auch als Nutzer-Video, wenn es vom Kanal
   *    des Interpreten kommt oder als erstes Ergebnis sehr beliebt ist (Label-Kanäle);
   * 3. offiziell vom Interpreten mit Länge ±3 s (Titel in anderer Schrift).
   * Liefert alle passenden IDs in dieser Reihenfolge (leer, wenn keins passt) – lässt
   * YouTube das erste nicht einbetten, kommt das nächste dran.
   * track: { title, artist, durationMs }; candidates: [{ id, type, title, byline, durationMs }]
   */
  function rankMusicVideos(track, candidates) {
    const titles = titleKeys(track.title);
    const names = artists(track.artist).map(normalize).filter((name) => name.length >= 2);
    if (titles.length === 0 || names.length === 0) return [];
    const channel = (c) => normalize(String(c.byline || "").split("•")[0]);
    const byArtist = (c) => {
      const ch = channel(c);
      return ch.length >= 2 && names.some((name) => ch.includes(name) || name.includes(ch));
    };
    const usable = (c) => c.id && c.type !== PODCAST && !NOT_ORIGINAL.test(c.title);
    const official = (c) => usable(c) && c.type !== UNOFFICIAL && byArtist(c);
    const lengthDiff = (c) =>
      track.durationMs == null || c.durationMs == null ? null : Math.abs(track.durationMs - c.durationMs);
    const byTitle = (c) =>
      official(c) && titles.some((key) => normalize(c.title).includes(key)) && (lengthDiff(c) ?? 0) <= MAX_LENGTH_DIFF_MS;
    const sameTitle = (c, index) =>
      usable(c) &&
      titles.includes(normalize(cleanTitle(c.title))) &&
      lengthDiff(c) !== null &&
      lengthDiff(c) <= SAME_LENGTH_MS &&
      (byArtist(c) || (index === 0 && parseViews(c.byline) >= POPULAR_VIEWS));
    const byLength = (c) => official(c) && lengthDiff(c) !== null && lengthDiff(c) <= SAME_LENGTH_MS;
    const ranked = [...candidates.filter(byTitle), ...candidates.filter(sameTitle), ...candidates.filter(byLength)];
    return [...new Set(ranked.map((c) => c.id))];
  }

  /** Das beste passende Video (siehe rankMusicVideos) oder `null`. */
  function pickMusicVideo(track, candidates) {
    return rankMusicVideos(track, candidates)[0] ?? null;
  }

  globalThis.PrismaVideoMatch = { normalize, artists, mainArtist, cleanTitle, parseLength, parseViews, rankMusicVideos, pickMusicVideo };
})();
