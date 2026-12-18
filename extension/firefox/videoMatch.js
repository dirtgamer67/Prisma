// Prisma-Brücke: Welches Suchergebnis ist das Musikvideo zum laufenden Lied?
// Reine Logik ohne Browser-Zugriff – wird auch von den Tests der Oberfläche geprüft
// (src/lib/videoMatch.test.ts).
// @ts-nocheck – die Erweiterung ist bewusst einfaches JavaScript ohne Typen.
"use strict";

(() => {
  /** Längenunterschied, ab dem ein Video nicht mehr zum Lied passt (Intro, andere Fassung). */
  const MAX_LENGTH_DIFF_MS = 15000;
  /** Ohne passenden Titel (z. B. japanischer Videotitel) nur bei fast gleicher Länge. */
  const SAME_LENGTH_MS = 3000;
  /** Fan-Videos, Cover, Lyric-Videos von Fremden – nie nehmen. */
  const UNOFFICIAL = "MUSIC_VIDEO_TYPE_UGC";

  /** Für Vergleiche: klein, Breitzeichen vereinheitlicht, ohne Leer- und Satzzeichen. */
  function normalize(text) {
    return String(text || "")
      .normalize("NFKC")
      .toLowerCase()
      .replace(/[\s\p{P}\p{S}]+/gu, "");
  }

  /** Erster Interpret aus "A und B", "A & B", "A, B", "A feat. B" … */
  function mainArtist(artist) {
    return String(artist || "").split(/\s*(?:,|&|\bund\b|\band\b|\bx\b|\bfeat\.?|\bft\.?)\s*/i)[0];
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
   * Das erste offizielle Video, dessen Titel das Lied und dessen Kanal den Interpreten
   * enthält und das ungefähr gleich lang ist. Sonst eins vom selben Interpreten mit
   * fast gleicher Länge (Titel in anderer Schrift). `null`, wenn keins passt.
   * track: { title, artist, durationMs }; candidates: [{ id, type, title, byline, durationMs }]
   */
  function pickMusicVideo(track, candidates) {
    const titles = titleKeys(track.title);
    const artist = normalize(mainArtist(track.artist));
    if (titles.length === 0 || !artist) return null;
    const official = (c) => c.id && c.type !== UNOFFICIAL && normalize(c.byline).includes(artist);
    const lengthDiff = (c) =>
      track.durationMs == null || c.durationMs == null ? null : Math.abs(track.durationMs - c.durationMs);
    const byTitle = (c) =>
      official(c) && titles.some((key) => normalize(c.title).includes(key)) && (lengthDiff(c) ?? 0) <= MAX_LENGTH_DIFF_MS;
    const byLength = (c) => official(c) && lengthDiff(c) !== null && lengthDiff(c) <= SAME_LENGTH_MS;
    return (candidates.find(byTitle) ?? candidates.find(byLength))?.id ?? null;
  }

  globalThis.PrismaVideoMatch = { normalize, mainArtist, cleanTitle, parseLength, pickMusicVideo };
})();
