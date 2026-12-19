import { describe, expect, it } from "vitest";
import { absorb, BREAK_AT, BREAK_TIME, detachIn, detachOut, neckPaths } from "./neck";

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
    expect(waist(BREAK_AT - 0.001)).toBeLessThan(20);
    expect(waist(BREAK_AT - 0.001)).toBeGreaterThan(5); // bleibt rund, keine Spitze
  });
  it("nach dem Riss zwei Nasen, am Ende nichts", () => {
    expect(neckPaths(g, BREAK_AT + 0.02).fill.split("Z").length - 1).toBe(2);
    expect(neckPaths(g, 1).fill).toBe("");
  });
  it("Tropfen sinkt ein, wippt kurz hoch und ist weg", () => {
    expect(absorb(0)).toBe(1);
    expect(absorb(1 / 3)).toBeCloseTo(0, 5);
    expect(absorb(2 / 3)).toBeGreaterThan(0.15);
    expect(absorb(1)).toBe(0);
  });
  it("kein Spalt: Brücke beginnt in der runden Unterkante der Form", () => {
    const pill = { cx: 200, top: 100, bottom: 130, width: 40, radius: 20 };
    const y = Number(neckPaths(pill, 0.2).fill.match(/-?[\d.]+/g)![1]);
    expect(y).toBeLessThan(100); // über der tiefsten Stelle, weil die Ecken rund sind
  });
  it("verlässt die runde Ecke nach unten, nicht seitlich in die Form", () => {
    const pill = { cx: 200, top: 100, bottom: 130, width: 40, radius: 20 };
    const n = neckPaths(pill, 0.2).fill.match(/-?[\d.]+/g)!.map(Number);
    expect(n[3]).toBeGreaterThan(n[1]); // erster Kontrollpunkt liegt tiefer als der Startpunkt
  });
  it("Fortschritt aus der Animation", () => {
    expect(detachIn(0)).toBe(0);
    expect(detachIn(BREAK_TIME)).toBe(BREAK_AT);
    expect(detachIn(1)).toBe(1);
    expect(detachOut(0)).toBe(1);
    expect(detachOut(1)).toBe(0);
  });
});
