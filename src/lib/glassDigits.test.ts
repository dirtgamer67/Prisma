import { describe, expect, it } from "vitest";
import { maskUrl, textElement, textWidth, viewBox } from "./glassDigits";

describe("Glas-Ziffern der Musik-Modus-Uhr", () => {
  it("Ziffern breit, Doppelpunkt schmal", () => {
    expect(textWidth("03:35")).toBe(4 * 36 + 18);
    expect(viewBox("03:35")).toEqual({ width: 162 + 12, height: 100 });
  });

  it("Text wird genau auf die Breite gestaucht", () => {
    expect(textElement("12:00")).toContain('textLength="162"');
    expect(textElement("12:00")).toContain('lengthAdjust="spacingAndGlyphs"');
  });

  it("Maske ist eine gültige SVG-Daten-Adresse", () => {
    const url = maskUrl("09:41");
    expect(url.startsWith('url("data:image/svg+xml,')).toBe(true);
    expect(decodeURIComponent(url.slice(24, -2))).toContain(">09:41</text>");
  });

  it("Sonderzeichen werden maskiert", () => {
    expect(textElement("<b>")).toContain("&#60;b&#62;");
  });
});
