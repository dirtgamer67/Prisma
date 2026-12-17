// Wo steht die Wiedergabe gerade? Windows meldet die Position nur ab und zu
// (bei Play, Pause, Spulen). Dazwischen rechnen wir mit der Uhr weiter.

import type { MediaInfo } from "./types";

/** Position in ms zum Zeitpunkt `nowMs` (Unix-ms), oder null, wenn unbekannt. */
export function positionAt(media: MediaInfo, nowMs: number): number | null {
  if (media.positionMs === null || media.positionAtMs === null) return null;
  const elapsed = media.playing ? Math.max(0, nowMs - media.positionAtMs) : 0;
  const position = media.positionMs + elapsed;
  return media.durationMs !== null ? Math.min(position, media.durationMs) : position;
}

/** "1:05" aus 65000 ms. */
export function formatTime(ms: number): string {
  const total = Math.max(0, Math.floor(ms / 1000));
  return `${Math.floor(total / 60)}:${String(total % 60).padStart(2, "0")}`;
}
