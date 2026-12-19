import { describe, expect, it } from "vitest";
import { blobDistance, boxDistance, mergeDistance, neckOutline, smin, type MergeScene } from "./glassMerge";

const panel = { x: 100, y: 0, width: 200, height: 100, radius: 18 };
const bar = { x: 0, y: 120, width: 400, height: 64, radius: 8 };

function scene(upperY: number, lowerY: number, bridge = 10): MergeScene {
  return { panel, bar, upper: { x: 200, y: upperY, r: 12 }, lower: { x: 200, y: lowerY, r: 14 }, fillet: 12, bridge };
}

describe("Abstandsfelder", () => {
  it("rundes Rechteck: innen negativ, auf dem Rand 0, außen positiv", () => {
    expect(boxDistance(panel, 200, 50)).toBeLessThan(0);
    expect(boxDistance(panel, 200, 100)).toBeCloseTo(0);
    expect(boxDistance(panel, 200, 110)).toBeCloseTo(10);
    // Ecke ist rund: diagonal außen weiter weg als die flache Kante
    expect(boxDistance(panel, 300, 100)).toBeGreaterThan(0);
  });

  it("Kreis", () => {
    expect(blobDistance({ x: 0, y: 0, r: 5 }, 8, 0)).toBeCloseTo(3);
    expect(blobDistance({ x: 0, y: 0, r: 5 }, 0, 0)).toBeCloseTo(-5);
  });

  it("weiches Minimum: zieht zusammen, solange beide näher als k/2 sind", () => {
    expect(smin(2, 2, 4)).toBeCloseTo(1);
    expect(smin(3, 5, 0)).toBe(3); // k = 0 → hartes Minimum
    expect(smin(9, 1, 4)).toBe(1); // weit auseinander → unverändert
  });
});

describe("Hals", () => {
  it("verbunden: die Mitte der Lücke ist Glas, daneben bleibt Luft", () => {
    const s = scene(106, 136);
    expect(mergeDistance(s, 200, 110)).toBeLessThan(0);
    expect(mergeDistance(s, 140, 110)).toBeGreaterThan(0);
  });

  it("getrennt: Luft zwischen Panel und Balken", () => {
    const s = scene(90, 152, 6);
    expect(mergeDistance(s, 200, 110)).toBeGreaterThan(0);
  });

  it("Umriss: geschlossene Fläche, Füße an Panel und Balken", () => {
    const out = neckOutline(scene(106, 136));
    expect(out.fill.startsWith("M")).toBe(true);
    expect(out.fill).toContain("Z");
    expect(out.rim.length).toBeGreaterThan(0);
    const [pl, pr] = out.panelFoot ?? [0, 0];
    const [bl, br] = out.barFoot ?? [0, 0];
    expect(pl).toBeLessThan(200);
    expect(pr).toBeGreaterThan(200);
    expect(bl).toBeLessThan(200);
    expect(br).toBeGreaterThan(200);
    expect(out.panelReach).toBeGreaterThan(0);
    expect(out.barReach).toBeGreaterThan(0);
  });

  it("Tropfen ganz in den Flächen versenkt → kein Hals", () => {
    const s = { ...scene(70, 170), fillet: 6, bridge: 0 };
    expect(neckOutline(s).fill).toBe("");
  });
});
