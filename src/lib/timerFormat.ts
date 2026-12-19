// Anzeige für den Timer im Kontrollzentrum (reine Logik, getestet).

/** 272000 → "4:32", 3723000 → "1:02:03". Rundet auf volle Sekunden auf (0,2 s Rest = "0:01"). */
export function formatTimer(ms: number): string {
  const total = Math.max(0, Math.ceil(ms / 1000));
  const h = Math.floor(total / 3600);
  const m = Math.floor((total % 3600) / 60);
  const s = total % 60;
  const ss = String(s).padStart(2, "0");
  return h > 0 ? `${h}:${String(m).padStart(2, "0")}:${ss}` : `${m}:${ss}`;
}

/** Restzeit jetzt: läuft er, aus dem Ende rechnen, sonst die gemeldete Restzeit. */
export function remainingNow(info: { remainingMs: number; running: boolean; endsAtMs: number | null }, nowMs: number): number {
  return info.running && info.endsAtMs !== null ? Math.max(0, info.endsAtMs - nowMs) : info.remainingMs;
}

/** Schnellwahl in Minuten. */
export const TIMER_PRESETS = [1, 3, 5, 10, 15, 25, 45, 60];

/** "5 min", "1 h", "1 h 30 min" – für Ansagen wie „Timer (5 min) abgelaufen“. */
export function describeDuration(ms: number): string {
  const minutes = Math.round(ms / 60_000);
  if (ms < 60_000) return `${Math.round(ms / 1000)} s`;
  const h = Math.floor(minutes / 60);
  const m = minutes % 60;
  return h > 0 ? (m > 0 ? `${h} h ${m} min` : `${h} h`) : `${m} min`;
}
