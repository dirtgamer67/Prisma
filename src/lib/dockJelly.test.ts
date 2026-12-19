import { describe, expect, it } from "vitest";
import { barJellyFrames } from "./dockJelly";

const ys = () => barJellyFrames().map((f) => Number(String(f.scale).split(" ")[1]));

describe("barJellyFrames", () => {
  it("startet und endet ohne Sprung", () => {
    const y = ys();
    expect(y[0]).toBe(1);
    expect(y[y.length - 1]).toBe(1);
  });
  it("schwingt sichtbar hoch und runter", () => {
    const y = ys();
    expect(Math.max(...y)).toBeGreaterThan(1.03);
    expect(Math.min(...y)).toBeLessThan(0.99);
  });
});
