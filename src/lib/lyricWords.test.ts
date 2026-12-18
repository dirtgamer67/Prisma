import { describe, expect, it } from "vitest";
import { singDuration, splitLyric } from "./lyricWords";

describe("splitLyric", () => {
  it("zerlegt lateinische Zeilen in Wörter, Zeit nach Zeichen verteilt", () => {
    const tokens = splitLyric("  Hi there  ");
    expect(tokens.map((t) => t.text)).toEqual(["Hi", " ", "there"]);
    expect(tokens[1].space).toBe(true);
    expect(tokens[0].start).toBe(0);
    expect(tokens[0].share).toBeCloseTo(2 / 7);
    expect(tokens[2].start).toBeCloseTo(2 / 7);
    expect(tokens[2].share).toBeCloseTo(5 / 7);
  });

  it("lässt japanische Zeichen einzeln aufleuchten", () => {
    const tokens = splitLyric("現象は ok");
    expect(tokens.map((t) => t.text)).toEqual(["現", "象", "は", " ", "ok"]);
    expect(tokens[4].start).toBeCloseTo(3 / 5);
  });

  it("leere Zeile ergibt nichts", () => {
    expect(splitLyric("   ")).toEqual([]);
  });
});

describe("singDuration", () => {
  it("nutzt den Großteil der Zeit bis zur nächsten Zeile", () => {
    expect(singDuration(4000, 30)).toBe(3400);
  });

  it("wird bei langer Pause nach der Zeile nicht endlos langsam", () => {
    expect(singDuration(20_000, 10)).toBe(3500);
  });

  it("kurze Zeilen und letzte Zeile", () => {
    expect(singDuration(400, 5)).toBe(400);
    expect(singDuration(null, 1)).toBe(600);
  });
});
