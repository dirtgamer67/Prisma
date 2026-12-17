import { describe, expect, it } from "vitest";
import { DEFAULT_MAGNIFY, magnify, scaleAt, withStrength } from "./magnify";

const centers = [24, 80, 136]; // drei Icons, 56 px Abstand

describe("scaleAt", () => {
  it("ist direkt unter der Maus maximal und am Rand 1", () => {
    expect(scaleAt(0, DEFAULT_MAGNIFY)).toBeCloseTo(DEFAULT_MAGNIFY.maxScale);
    expect(scaleAt(DEFAULT_MAGNIFY.range, DEFAULT_MAGNIFY)).toBe(1);
    expect(scaleAt(-1000, DEFAULT_MAGNIFY)).toBe(1);
  });

  it("wird mit dem Abstand kleiner", () => {
    expect(scaleAt(20, DEFAULT_MAGNIFY)).toBeGreaterThan(scaleAt(60, DEFAULT_MAGNIFY));
  });
});

describe("magnify", () => {
  it("ohne Maus bleibt alles unverändert", () => {
    expect(magnify(centers, null)).toEqual(centers.map(() => ({ scale: 1, shift: 0 })));
  });

  it("Maus über dem mittleren Icon: Mitte bleibt, Nachbarn weichen symmetrisch aus", () => {
    const [left, middle, right] = magnify(centers, 80);
    expect(middle.scale).toBeCloseTo(DEFAULT_MAGNIFY.maxScale);
    expect(middle.shift).toBeCloseTo(0);
    expect(left.shift).toBeLessThan(0);
    expect(right.shift).toBeCloseTo(-left.shift);
    expect(left.scale).toBeCloseTo(right.scale);
  });

  it("Maus weit weg: keine Vergrößerung", () => {
    expect(magnify(centers, 2000).every((t) => t.scale === 1 && t.shift === 0)).toBe(true);
  });
});

describe("withStrength", () => {
  const full = [
    { scale: 1.6, shift: -20 },
    { scale: 1.2, shift: 10 },
  ];

  it("lässt bei Stärke 1 alles, wie es ist", () => {
    expect(withStrength(full, 1)).toEqual(full);
  });

  it("schaltet bei Stärke 0 die Vergrößerung ab", () => {
    expect(withStrength(full, 0)).toEqual([
      { scale: 1, shift: -0 },
      { scale: 1, shift: 0 },
    ]);
  });

  it("halbiert bei Stärke 0,5 Vergrößerung und Verschiebung", () => {
    const half = withStrength(full, 0.5);
    expect(half[0].scale).toBeCloseTo(1.3);
    expect(half[0].shift).toBeCloseTo(-10);
  });
});
