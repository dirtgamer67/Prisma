// Eine Songtext-Zeile für den Karaoke-Effekt zerlegen: Wörter (bei Japanisch/Chinesisch/
// Koreanisch einzelne Zeichen) und wann jedes davon „gesungen“ wird.
// YT Music liefert nur Zeitstempel pro Zeile – innerhalb der Zeile verteilen wir die Zeit
// nach Anzahl der Zeichen. Das ist eine Schätzung, wirkt aber natürlich.

/** Schriftzeichen, bei denen jedes Zeichen einzeln aufleuchtet (keine Leerzeichen zwischen Wörtern). */
const CJK = /[぀-ヿ㐀-鿿豈-﫿가-힯ｦ-ﾟ]/u;

/** Wie lange eine Zeile mindestens bzw. pro Zeichen höchstens zum Singen braucht (ms). */
const MIN_SING_MS = 600;
const MAX_MS_PER_CHAR = 350;
/** Anteil der Zeit bis zur nächsten Zeile, der gesungen wird (Rest = Atempause). */
const SING_SHARE = 0.85;

export interface LyricToken {
  text: string;
  /** Leerraum zwischen Wörtern: wird nicht animiert. */
  space: boolean;
  /** Beginn (0..1) und Länge (0..1) des Aufleuchtens, bezogen auf die Sing-Dauer der Zeile. */
  start: number;
  share: number;
}

/** Zerlegt eine Zeile in Wörter bzw. Zeichen samt Anteil an der Sing-Dauer. */
export function splitLyric(text: string): LyricToken[] {
  const parts: string[] = [];
  for (const piece of text.trim().split(/(\s+)/u)) {
    if (!piece) continue;
    if (CJK.test(piece)) parts.push(...Array.from(piece));
    else parts.push(piece);
  }
  const weight = (part: string) => (/^\s+$/u.test(part) ? 0 : Array.from(part).length);
  const total = parts.reduce((sum, part) => sum + weight(part), 0) || 1;
  let before = 0;
  return parts.map((part) => {
    const w = weight(part);
    const token = { text: part, space: w === 0, start: before / total, share: w / total };
    before += w;
    return token;
  });
}

/**
 * Wie lange (ms) die Zeile zum Aufleuchten bekommt.
 * @param gapMs Zeit bis zur nächsten Zeile (null = letzte Zeile)
 * @param chars Anzahl Zeichen ohne Leerzeichen
 */
export function singDuration(gapMs: number | null, chars: number): number {
  const longest = Math.max(MIN_SING_MS, chars * MAX_MS_PER_CHAR);
  if (gapMs === null || gapMs <= 0) return longest;
  return Math.max(Math.min(gapMs * SING_SHARE, longest), Math.min(MIN_SING_MS, gapMs));
}
