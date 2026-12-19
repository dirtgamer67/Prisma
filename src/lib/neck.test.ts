import { describe, expect, it } from "vitest";
import { BREAK_AT, detachIn, detachOut, neckPaths } from "./neck";

const g = { cx: 200, top: 100, bottom: 112, width: 300 };

describe("neckPaths", () => {
  it("zeichnet am Anfang eine breite Brücke", () => {
    const { fill, edges } = neckPaths(g, 0);
    expect(fill.startsWith("M")).toBe(true);
    expect(fill.endsWith("Z")).toBe(true);
    expect(edges.split("M").length - 1).toBe(2); // linke + rechte Kante
  });
  it("Taille wird schmaler", () => {
    const waist = (p: number) => {
      const nums = neckPaths(g, p).fill.match(/-?[\d.]+/g)!.map(Number);
      return 200 - nums[6]; // x der Taille links (4. Punkt)
    };
    expect(waist(0.1)).toBeGreaterThan(waist(0.4));
    expect(waist(BREAK_AT - 0.01)).toBeLessThan(5);
  });
  it("nach dem Riss zwei Nasen, am Ende nichts", () => {
    expect(neckPaths(g, BREAK_AT + 0.05).fill.split("Z").length - 1).toBe(2);
    expect(neckPaths(g, 1).fill).toBe("");
  });
  it("Fortschritt aus der Animation", () => {
    expect(detachIn(0)).toBe(0);
    expect(detachIn(0.85)).toBe(1);
    expect(detachIn(0.425)).toBeCloseTo(0.5, 2); // weich, in der Mitte genau halb
    expect(detachOut(0)).toBe(1);
    expect(detachOut(1)).toBe(0);
  });
});
