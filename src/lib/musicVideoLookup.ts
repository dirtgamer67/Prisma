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
  pickMusicVideo(track: Track, candidates: (RawCandidate & { durationMs: number | null })[]): string | null;
}
const match = () => (globalThis as unknown as { PrismaVideoMatch: VideoMatch }).PrismaVideoMatch;

/** Gleiche Suchanfrage wie die Erweiterung: Hauptinterpret + Titel ohne Zusätze. */
export function searchQuery(track: Track): string {
  const m = match();
  return `${m.mainArtist(track.artist)} ${m.cleanTitle(track.title)}`.trim();
}

/** Passendes Video aus den Treffern (Länge steht am Ende der Zeile „Kanal • Aufrufe • 3:34“). */
export function pickFrom(track: Track, raw: RawCandidate[]): string | null {
  const m = match();
  const candidates = raw.map((c) => ({ ...c, durationMs: m.parseLength(c.byline.split("•").pop() ?? "") }));
  return m.pickMusicVideo(track, candidates);
}

const memo = new Map<string, string | null>();
const key = (track: Track) => `${track.artist}\u0000${track.title}`;

/** Video-ID zum Lied (gemerkt, auch „nichts gefunden“). Fehler der Suche gehen an den Aufrufer. */
export async function findMusicVideo(track: Track, search: (query: string) => Promise<RawCandidate[]>): Promise<string | null> {
  if (!track.title.trim() || !track.artist.trim()) return null;
  const k = key(track);
  if (memo.has(k)) return memo.get(k) ?? null;
  const id = pickFrom(track, await search(searchQuery(track)));
  if (memo.size > 300) memo.clear();
  memo.set(k, id);
  return id;
}
