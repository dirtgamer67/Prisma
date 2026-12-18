// Tests für die zwei Player-Plätze des Musik-Modus (videoSlots.ts).
import { describe, expect, it } from "vitest";
import { EMPTY_PLAN, PRELOAD_LEAD_MS, planSlots, preloadDelay } from "./videoSlots";

describe("Player-Plätze", () => {
  it("erstes Video in Platz 0, ohne Vorladen ist der andere leer", () => {
    expect(planSlots(EMPTY_PLAN, "a", null)).toEqual({ slots: ["a", null], active: 0 });
  });

  it("lädt das nächste Video im freien Platz vor", () => {
    const plan = planSlots({ slots: ["a", null], active: 0 }, "a", "b");
    expect(plan).toEqual({ slots: ["a", "b"], active: 0 });
  });

  it("Liedwechsel: der vorgeladene Platz wird sichtbar, der alte wird frei", () => {
    const plan = planSlots({ slots: ["a", "b"], active: 0 }, "b", null);
    expect(plan).toEqual({ slots: [null, "b"], active: 1 });
  });

  it("übersprungenes Lied (nicht vorgeladen): neu im bisherigen Platz", () => {
    const plan = planSlots({ slots: ["a", "b"], active: 0 }, "c", null);
    expect(plan).toEqual({ slots: ["c", null], active: 0 });
  });

  it("Wiederholen: nächstes = laufendes Video, kein zweiter Player", () => {
    expect(planSlots({ slots: ["a", null], active: 0 }, "a", "a")).toEqual({ slots: ["a", null], active: 0 });
  });

  it("ohne Video sind beide Plätze leer", () => {
    expect(planSlots({ slots: ["a", "b"], active: 1 }, null, "b").slots).toEqual([null, null]);
  });
});

describe("Zeitpunkt fürs Vorladen", () => {
  it("startet die Vorlaufzeit vor Liedende", () => {
    expect(preloadDelay(60_000, 200_000)).toBe(140_000 - PRELOAD_LEAD_MS);
  });
  it("sofort, wenn das Ende schon nah ist; nie ohne Länge", () => {
    expect(preloadDelay(199_000, 200_000)).toBe(0);
    expect(preloadDelay(1_000, null)).toBeNull();
    expect(preloadDelay(null, 200_000)).toBeNull();
  });
});
