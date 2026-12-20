// Musikvideo für Lieder aus anderen Apps (Spotify, Apple Music, …): Prisma sucht selbst bei YT Music
// (Rust: src-tauri/src/video_search.rs) und wählt mit derselben Regel wie die Firefox-Erweiterung
// (extension/firefox/videoMatch.js) das offizielle Video. Mit YT Music liefert die Erweiterung die ID schon mit.
import "../../extension/firefox/videoMatch.js";

export interface RawCandidate {
  id: string;
  type: string | null;
  title: string;
  byline: string;
}
export interface Track {
  title: string;
  artist: string;
  durationMs: number | null;
}
interface VideoMatch {
  mainArtist(artist: string): string;
  cleanTitle(title: string): string;
  parseLength(text: string): number | null;
  rankMusicVideos(track: Track, candidates: (RawCandidate & { durationMs: number | null })[]): string[];
}
const match = () => (globalThis as unknown as { PrismaVideoMatch: VideoMatch }).PrismaVideoMatch;

/** Gleiche Suchanfrage wie die Erweiterung: Hauptinterpret + Titel ohne Zusätze. */
export function searchQuery(track: Track): string {
  const m = match();
  return `${m.mainArtist(track.artist)} ${m.cleanTitle(track.title)}`.trim();
}

/** Passende Videos aus den Treffern, bestes zuerst (Länge steht am Ende der Zeile „Kanal • Aufrufe • 3:34“). */
export function rankFrom(track: Track, raw: RawCandidate[]): string[] {
  const m = match();
  const candidates = raw.map((c) => ({ ...c, durationMs: m.parseLength(c.byline.split("•").pop() ?? "") }));
  return m.rankMusicVideos(track, candidates);
}

const memo = new Map<string, string[]>();
const key = (track: Track) => `${track.artist}\u0000${track.title}`;

/**
 * Passende Video-IDs zum Lied, bestes zuerst (gemerkt, auch „nichts gefunden“ = leer).
 * Lässt YouTube eins nicht einbetten, nimmt der Musik-Modus das nächste. Fehler der Suche gehen an den Aufrufer.
 */
export async function findMusicVideos(track: Track, search: (query: string) => Promise<RawCandidate[]>): Promise<string[]> {
  if (!track.title.trim() || !track.artist.trim()) return [];
  const k = key(track);
  const known = memo.get(k);
  if (known) return known;
  const ids = rankFrom(track, await search(searchQuery(track)));
  if (memo.size > 300) memo.clear();
  memo.set(k, ids);
  return ids;
}
