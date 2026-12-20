// „Läuft gerade“ für Apps ohne Warteschlange (Spotify, Apple Music, …): Windows meldet nur das
// laufende Lied – also zeigt die Liste es oben und darunter die zuletzt gespielten (neueste zuerst).
// Reine Logik, getestet in playHistory.test.ts. YT Music liefert über die Erweiterung die echte Warteschlange.
import type { MediaInfo, QueueItem } from "./types";

/** So viele Einträge passen in die Liste (laufendes Lied + Verlauf). */
export const HISTORY_SIZE = 7;

export interface HistoryTrack {
  key: string;
  title: string;
  artist: string;
  cover: string | null;
}

const keyOf = (media: Pick<MediaInfo, "artist" | "title">) => `${media.artist}\u0000${media.title}`;

/**
 * Neuer Stand: laufendes Lied vorne, jedes Lied nur einmal. Gleiches Lied → nur das Cover
 * nachtragen (es kommt bei Windows oft erst kurz nach dem Titel).
 */
export function recordTrack(history: readonly HistoryTrack[], media: MediaInfo | null): HistoryTrack[] {
  if (!media || !media.title.trim()) return history as HistoryTrack[];
  const key = keyOf(media);
  const head = history[0];
  if (head?.key === key) {
    return media.cover && media.cover !== head.cover ? [{ ...head, cover: media.cover }, ...history.slice(1)] : (history as HistoryTrack[]);
  }
  const track = { key, title: media.title, artist: media.artist, cover: media.cover };
  return [track, ...history.filter((t) => t.key !== key)].slice(0, HISTORY_SIZE);
}

/** Für SceneQueue: erstes = läuft gerade (nur wenn es wirklich das laufende Lied ist). */
export function historyItems(history: readonly HistoryTrack[], media: MediaInfo | null): QueueItem[] {
  const currentKey = media ? keyOf(media) : null;
  return history.map((t) => ({
    videoId: t.key,
    title: t.title,
    artist: t.artist,
    thumbnail: t.cover,
    current: t.key === currentKey,
  }));
}
