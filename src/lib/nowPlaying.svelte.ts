// Gemeinsamer Musik-Stand für Widget, Mini-Player und Musik-Modus:
// was spielt, Cover-Farbe, Songtext (mit Versatz pro Lied) und die gerade gesungene Zeile.
// Muss beim Erzeugen einer Komponente aufgerufen werden (nutzt $effect).

import * as api from "./api";
import { accentFromImage, type Rgb } from "./coverColor";
import { lineAt, msUntilNext, offsetKey, parseLrc, shiftLines, type LyricLine } from "./lyrics";
import { positionAt } from "./mediaClock";
import type { Lyrics, MediaInfo } from "./types";

export interface NowPlaying {
  readonly media: MediaInfo | null;
  readonly accent: Rgb | null;
  readonly lyrics: Lyrics | null;
  /** Zeilen mit Zeitstempel (leer, wenn es nur Text ohne Zeiten gibt). */
  readonly lines: LyricLine[];
  /** Index der gesungenen Zeile, -1 = noch keine. */
  readonly lineIndex: number;
  readonly loadingLyrics: boolean;
  /** Versatz des Songtexts für dieses Lied in ms (positiv = später). */
  readonly offsetMs: number;
  /** Text früher (negativ) oder später (positiv) schieben – gilt in allen Fenstern. */
  nudgeOffset(deltaMs: number): void;
}

export function createNowPlaying(): NowPlaying {
  let media = $state<MediaInfo | null>(null);
  let accent = $state<Rgb | null>(null);
  let lyrics = $state<Lyrics | null>(null);
  let loadingLyrics = $state(false);
  let lineIndex = $state(-1);
  let offsets = $state<Record<string, number>>({});
  const offsetMs = $derived(media ? (offsets[offsetKey(media)] ?? 0) : 0);
  const parsed = $derived(lyrics?.synced ? parseLrc(lyrics.synced) : []);
  const lines = $derived(shiftLines(parsed, offsetMs));

  // Versatz pro Lied (settings.json) – Rust meldet jede Änderung an alle Fenster.
  $effect(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    let heard = false;
    api
      .onLyricsOffsets((next) => {
        heard = true;
        offsets = next;
      })
      .then((fn) => (disposed ? fn() : (unlisten = fn)))
      .catch((err) => api.reportError("Songtext-Versatz abonnieren", err));
    api
      .getLyricsOffsets()
      .then((current) => !heard && (offsets = current))
      .catch((err) => api.reportError("Songtext-Versatz laden", err));
    return () => {
      disposed = true;
      unlisten?.();
    };
  });

  // Wiedergabe abonnieren (Rust meldet nur echte Änderungen).
  $effect(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    api
      .onMediaChanged((next) => (media = next))
      .then((fn) => (disposed ? fn() : (unlisten = fn)))
      .catch((err) => api.reportError("Medien-Ereignis abonnieren", err));
    api
      .getMedia()
      .then((current) => media === null && (media = current))
      .catch((err) => api.reportError("Medien-Stand laden", err));
    return () => {
      disposed = true;
      unlisten?.();
    };
  });

  // Akzentfarbe nur neu berechnen, wenn sich das Cover ändert.
  let lastCover: string | null = null;
  $effect(() => {
    const cover = media?.cover ?? null;
    if (cover === lastCover) return;
    lastCover = cover;
    if (!cover) {
      accent = null;
      return;
    }
    accentFromImage(cover)
      .then((color) => cover === lastCover && (accent = color))
      .catch((err) => api.reportError("Cover-Farbe", err));
  });

  // Songtext laden, sobald ein neuer Titel läuft. Kommt die Video-ID erst später
  // (Erweiterung), wird nochmal gefragt – lrclib ist in Rust zwischengespeichert.
  let songKey: string | null = null;
  let requestKey: string | null = null;
  $effect(() => {
    const current = media;
    const song = current ? `${current.artist}\u001f${current.title}` : null;
    const request = current ? `${song}\u001f${current.videoId ?? ""}` : null;
    if (request === requestKey) return;
    requestKey = request;
    if (song !== songKey) {
      songKey = song;
      lyrics = null;
    }
    if (!current) return;
    loadingLyrics = true;
    api
      .getLyrics(current)
      .then((found) => {
        if (requestKey !== request) return;
        if (found || lyrics === null) lyrics = found;
      })
      .catch((err) => api.reportError("Songtext laden", err))
      .finally(() => requestKey === request && (loadingLyrics = false));
  });

  // Zeile weiterschalten: ein Timer genau bis zum nächsten Zeitstempel, kein Polling.
  $effect(() => {
    const current = media;
    const synced = lines;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const tick = () => {
      const position = current ? positionAt(current, Date.now()) : null;
      if (!current || position === null || synced.length === 0) {
        lineIndex = -1;
        return;
      }
      lineIndex = lineAt(synced, position);
      const wait = current.playing ? msUntilNext(synced, position) : null;
      if (wait !== null) timer = setTimeout(tick, wait + 20);
    };
    tick();
    return () => clearTimeout(timer);
  });

  return {
    get media() {
      return media;
    },
    get accent() {
      return accent;
    },
    get lyrics() {
      return lyrics;
    },
    get lines() {
      return lines;
    },
    get lineIndex() {
      return lineIndex;
    },
    get loadingLyrics() {
      return loadingLyrics;
    },
    get offsetMs() {
      return offsetMs;
    },
    nudgeOffset(deltaMs: number) {
      if (!media) return;
      const key = offsetKey(media);
      const next = (offsets[key] ?? 0) + deltaMs;
      offsets = { ...offsets, [key]: next }; // sofort sichtbar, Rust bestätigt per Ereignis
      api.setLyricsOffset(key, next).catch((err) => api.reportError("Songtext-Versatz speichern", err));
    },
  };
}

/** CSS-Farbe für den Akzent (weiß, solange das Cover keine kräftige Farbe hat). */
export function accentCss(accent: Rgb | null): string {
  return accent ? `rgb(${accent.r} ${accent.g} ${accent.b})` : "rgba(255, 255, 255, 0.85)";
}
