import { describe, expect, it } from "vitest";
import { MIN_TEXT_LUMINANCE, accentFromPixels, luminance, readable } from "./coverColor";

const pixel = (r: number, g: number, b: number, a = 255) => [r, g, b, a];

describe("accentFromPixels", () => {
  it("nimmt die kräftige Farbe statt Grau", () => {
    const data = [...pixel(128, 128, 128), ...pixel(128, 128, 128), ...pixel(220, 40, 40), ...pixel(220, 40, 40)];
    expect(accentFromPixels(data)).toEqual({ r: 220, g: 40, b: 40 });
  });

  it("liefert null für ein graues Bild", () => {
    expect(accentFromPixels([...pixel(90, 90, 90), ...pixel(200, 200, 200)])).toBeNull();
  });

  it("ignoriert durchsichtige Pixel", () => {
    const data = [...pixel(0, 0, 255, 0), ...pixel(30, 200, 60), ...pixel(30, 200, 60)];
    expect(accentFromPixels(data)).toEqual({ r: 30, g: 200, b: 60 });
  });
});

describe("lesbare Textfarbe", () => {
  it("hellt dunkles Blau auf, bis es lesbar ist – Farbton bleibt blau", () => {
    const text = readable({ r: 40, g: 50, b: 170 });
    expect(luminance(text)).toBeGreaterThanOrEqual(MIN_TEXT_LUMINANCE);
    expect(text.b).toBeGreaterThan(text.r);
    expect(text.b).toBeGreaterThan(text.g);
  });

  it("lässt helle Farben unverändert", () => {
    expect(readable({ r: 250, g: 200, b: 120 })).toEqual({ r: 250, g: 200, b: 120 });
  });

  it("Schwarz wird hellgrau", () => {
    expect(luminance(readable({ r: 0, g: 0, b: 0 }))).toBeGreaterThanOrEqual(MIN_TEXT_LUMINANCE);
  });
});
