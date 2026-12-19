import { describe, expect, it } from "vitest";
import { displacementMap } from "./glassRefract";

/** Quadrat in der Mitte mit weichem Rand (Deckkraft fällt nach außen ab). */
function softSquare(size: number): Float32Array {
  const alpha = new Float32Array(size * size);
  const c = (size - 1) / 2;
  for (let y = 0; y < size; y++) {
    for (let x = 0; x < size; x++) {
      const d = Math.max(Math.abs(x - c), Math.abs(y - c));
      alpha[y * size + x] = Math.min(1, Math.max(0, (size * 0.35 - d) / 4));
    }
  }
  return alpha;
}

const px = (map: Uint8ClampedArray, size: number, x: number, y: number) => {
  const i = (y * size + x) * 4;
  return { r: map[i], g: map[i + 1] };
};

describe("Randbrechung der Glas-Uhr", () => {
  const size = 41;
  const map = displacementMap(softSquare(size), size, size);

  it("innen und außen keine Verschiebung", () => {
    expect(px(map, size, 20, 20)).toEqual({ r: 128, g: 128 });
    expect(px(map, size, 0, 0)).toEqual({ r: 128, g: 128 });
  });

  it("am Rand zeigt die Karte nach außen", () => {
    expect(px(map, size, 32, 20).r).toBeGreaterThan(160); // rechter Rand → nach rechts
    expect(px(map, size, 8, 20).r).toBeLessThan(96); // linker Rand → nach links
    expect(px(map, size, 20, 8).g).toBeLessThan(96); // oberer Rand → nach oben
  });

  it("leere Form bleibt neutral", () => {
    const empty = displacementMap(new Float32Array(16), 4, 4);
    expect([...empty.slice(0, 4)]).toEqual([128, 128, 128, 255]);
  });
});
