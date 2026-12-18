// Nachregeln des Musikvideos (PLAN.md, „Musikvideo-Sync“):
// unter 0,08 s nichts tun, bis 2 s über das Tempo (0,95–1,05) angleichen, darüber springen.
// Reine Rechnung ohne Player – die Video-Seite führt den Schritt aus.

/** Abweichung, die man nicht sieht: nichts tun. */
export const DEADBAND_S = 0.08;
/** Ab hier wieder normales Tempo, wenn wir gerade angleichen (verhindert Hin-und-her). */
export const SETTLED_S = 0.03;
/** Bis hierhin wird über das Tempo angeglichen, darüber gesprungen. */
export const MAX_RATE_DRIFT_S = 2;
export const MIN_RATE = 0.95;
export const MAX_RATE = 1.05;
/** Wie stark das Tempo auf die Abweichung reagiert: 0,1 s daneben → 5 % schneller/langsamer. */
const GAIN = 0.5;

export type SyncStep = { kind: "hold" } | { kind: "rate"; rate: number } | { kind: "seek"; to: number };

/**
 * Was ist zu tun? `videoS` = wo das Video steht, `targetS` = wo die Musik steht,
 * `rate` = aktuelles Tempo des Videos, `seekLeadS` = wie weit wir beim Springen vorhalten,
 * weil das Video nach dem Springen kurz lädt.
 */
export function syncStep(videoS: number, targetS: number, rate: number, seekLeadS = 0): SyncStep {
  const drift = videoS - targetS; // positiv: Video ist voraus
  const size = Math.abs(drift);
  if (size > MAX_RATE_DRIFT_S) return { kind: "seek", to: Math.max(0, targetS + seekLeadS) };

  const adjusting = rate !== 1;
  if (size <= (adjusting ? SETTLED_S : DEADBAND_S)) {
    return adjusting ? { kind: "rate", rate: 1 } : { kind: "hold" };
  }
  const wanted = round2(clamp(1 - drift * GAIN, MIN_RATE, MAX_RATE));
  return wanted === rate ? { kind: "hold" } : { kind: "rate", rate: wanted };
}

/**
 * Vorhalt fürs nächste Springen lernen: Lag das Video nach dem letzten Sprung
 * `driftAfterSeekS` daneben (negativ = hinterher), halten wir nächstes Mal so viel mehr vor.
 */
export function nextSeekLead(leadS: number, driftAfterSeekS: number): number {
  return round2(clamp(leadS - driftAfterSeekS, 0, 1.5));
}

function clamp(value: number, min: number, max: number): number {
  return Math.min(max, Math.max(min, value));
}

function round2(value: number): number {
  return Math.round(value * 100) / 100;
}

/** Abweichungen (ms) sammeln; alle `every` Werte Mittel und Höchstwert melden. */
export function createDriftStats(every: number, report: (averageMs: number, maxMs: number) => void) {
  let values: number[] = [];
  return {
    add(valueMs: number) {
      values.push(valueMs);
      if (values.length < every) return;
      report(values.reduce((sum, v) => sum + v, 0) / values.length, Math.max(...values));
      values = [];
    },
  };
}
