// Songtexte im LRC-Format ("[01:23.45]Zeile") zerlegen und die passende Zeile finden.

export interface LyricLine {
  /** Zeitpunkt in ms ab Liedanfang. */
  timeMs: number;
  text: string;
}

/** Alle Zeilen verschieben: positiv = Text kommt später (Feinjustieren pro Lied). */
export function shiftLines(lines: LyricLine[], offsetMs: number): LyricLine[] {
  if (offsetMs === 0) return lines;
  return lines.map((line) => ({ ...line, timeMs: Math.max(0, line.timeMs + offsetMs) }));
}

/** Unter diesem Namen merkt sich Prisma den Versatz: Video-ID, sonst Interpret + Titel. */
export function offsetKey(media: { videoId: string | null; artist: string; title: string }): string {
  return media.videoId ?? `${media.artist}\u001f${media.title}`;
}

const TIME_TAG = /\[(\d+):(\d{1,2})(?:[.:](\d{1,3}))?\]/g;

/** LRC-Text in sortierte Zeilen zerlegen. Kopfzeilen wie "[ar:Band]" werden übersprungen. */
export function parseLrc(lrc: string): LyricLine[] {
  const lines: LyricLine[] = [];
  for (const raw of lrc.split(/\r?\n/)) {
    const times: number[] = [];
    let rest = raw;
    TIME_TAG.lastIndex = 0;
    let match: RegExpExecArray | null;
    // Eine Zeile kann mehrere Zeitstempel haben: "[00:12.00][00:40.00]Refrain"
    while ((match = TIME_TAG.exec(raw)) !== null && match.index === raw.length - rest.length) {
      const [tag, min, sec, frac = "0"] = match;
      times.push(Number(min) * 60_000 + Number(sec) * 1000 + Number(frac.padEnd(3, "0")));
      rest = rest.slice(tag.length);
    }
    for (const timeMs of times) lines.push({ timeMs, text: rest.trim() });
  }
  return lines.sort((a, b) => a.timeMs - b.timeMs);
}

/** Index der Zeile, die bei `positionMs` gesungen wird (-1 = vor der ersten Zeile). */
export function lineAt(lines: LyricLine[], positionMs: number): number {
  let index = -1;
  for (let i = 0; i < lines.length && lines[i].timeMs <= positionMs; i++) index = i;
  return index;
}

/** Wie lange bis zur nächsten Zeile? null = keine mehr. */
export function msUntilNext(lines: LyricLine[], positionMs: number): number | null {
  const next = lines.find((line) => line.timeMs > positionMs);
  return next ? next.timeMs - positionMs : null;
}
