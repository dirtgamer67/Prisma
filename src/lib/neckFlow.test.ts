import { describe, expect, it } from "vitest";
import { mergeDistance } from "./glassMerge";
import { absorb, BREAK_TIME, neckState } from "./neckFlow";

const bar = { x: 0, y: 530, width: 500, height: 64, radius: 8 };
/** Panel mit `gap` px Luft über dem Balken. */
const panel = (gap: number) => ({ x: 150, y: 530 - gap - 240, width: 200, height: 240, radius: 18 });

describe("Einsaugen", () => {
  it("startet bei 1, endet bei 0 und wippt dazwischen einmal hoch", () => {
    expect(absorb(0)).toBeCloseTo(1);
    expect(absorb(1)).toBeCloseTo(0);
    const values = Array.from({ length: 41 }, (_, i) => absorb(i / 40));
    const rises = values.filter((v, i) => i > 0 && v > values[i - 1] + 1e-6).length;
    expect(rises).toBeGreaterThan(0);
  });
});

describe("Ablauf beim Öffnen", () => {
  it("am Anfang dick verbunden: Mitte zwischen Panel und Balken ist Glas", () => {
    const s = neckState(panel(12), bar, 0.05, false);
    expect(s?.connected).toBe(true);
    expect(mergeDistance(s!.scene, 250, 524)).toBeLessThan(0);
  });

  it("kurz nach dem Riss getrennt, danach ist der Hals weg", () => {
    const after = neckState(panel(40), bar, BREAK_TIME + 0.02, false);
    expect(after?.connected).toBe(false);
    expect(neckState(panel(12), bar, BREAK_TIME + 0.31, false)).toBeNull();
  });

  it("die Brücke ist nie stärker als die Lücke (keine Wand über die ganze Breite)", () => {
    const s = neckState(panel(8), bar, 0.1, false);
    expect(s!.scene.bridge).toBeLessThanOrEqual(8);
    expect(mergeDistance(s!.scene, 160, 526)).toBeGreaterThan(0); // am Panel-Rand bleibt Luft
  });

  it("Hals sitzt mittig unter dem Panel, aber nie über dem Balkenende", () => {
    expect(neckState(panel(12), bar, 0.1, false)!.scene.upper.x).toBe(250);
    const edge = neckState({ ...panel(12), x: -150 }, bar, 0.1, false);
    expect(edge!.scene.upper.x).toBe(12);
  });
});

describe("Ablauf beim Schließen", () => {
  it("wächst aus dem Nichts und ist am Ende verbunden", () => {
    const start = neckState(panel(12), bar, 0, true)!;
    expect(mergeDistance(start.scene, 250, 524)).toBeGreaterThan(0);
    const end = neckState(panel(12), bar, 0.6, true)!;
    expect(end.connected).toBe(true);
    expect(neckState(panel(12), bar, 1, true)).toBeNull();
  });
});

it("ohne Panel-Größe oder wenn das Panel im Balken steckt: kein Hals", () => {
  expect(neckState({ ...panel(12), width: 0 }, bar, 0.1, false)).toBeNull();
  expect(neckState(panel(-5), bar, 0.1, false)).toBeNull();
});
