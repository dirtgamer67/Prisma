import { describe, expect, it } from "vitest";
import { accentFromPixels } from "./coverColor";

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
