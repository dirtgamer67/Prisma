// Zwei feste Plätze für YouTube-Player im Musik-Modus: einer spielt sichtbar das
// laufende Lied, der andere lädt kurz vor Liedende das Video des nächsten vor.
// Beim Wechsel tauschen nur die Rollen – ein iframe darf nie im DOM umziehen,
// sonst lädt er neu. Reine Logik, getestet in videoSlots.test.ts.

export type Slots = [string | null, string | null];

export interface SlotPlan {
  slots: Slots;
  /** Platz, der sichtbar im Takt der Musik spielt. */
  active: 0 | 1;
}

/**
 * current: Video des laufenden Lieds (null = keins → beide Plätze leer).
 * preload: Video, das jetzt vorgeladen werden soll (null = gerade keins).
 */
export function planSlots(previous: SlotPlan, current: string | null, preload: string | null): SlotPlan {
  if (!current) return { slots: [null, null], active: previous.active };
  // Steckt das Video schon in einem Platz (vorgeladen oder läuft schon)? Dann der.
  let active: 0 | 1;
  if (previous.slots[previous.active] === current) active = previous.active;
  else if (previous.slots[other(previous.active)] === current) active = other(previous.active);
  else active = previous.active; // neu laden im bisherigen Platz (schneller: Player ist schon da)
  const slots: Slots = [null, null];
  slots[active] = current;
  slots[other(active)] = preload && preload !== current ? preload : null;
  return { slots, active };
}

export const EMPTY_PLAN: SlotPlan = { slots: [null, null], active: 0 };

function other(index: 0 | 1): 0 | 1 {
  return index === 0 ? 1 : 0;
}

/** Ab wie vielen ms vor Liedende das nächste Video startet (YouTube blendet ~3 s Titel ein). */
export const PRELOAD_LEAD_MS = 5000;

/** Wann (ms ab jetzt) das Vorladen beginnen soll; null = nicht (keine Länge/Position bekannt). */
export function preloadDelay(positionMs: number | null, durationMs: number | null): number | null {
  if (positionMs === null || !durationMs) return null;
  return Math.max(0, durationMs - positionMs - PRELOAD_LEAD_MS);
}
