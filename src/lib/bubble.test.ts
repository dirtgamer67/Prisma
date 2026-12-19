import { describe, expect, it } from "vitest";
import { spring } from "./bubble";

describe("Feder", () => {
  it("startet bei 0, endet genau bei 1 und schwingt dazwischen über 1", () => {
    expect(spring(0, 7, 10)).toBe(0);
    expect(spring(1, 7, 10)).toBe(1);
    const peak = Math.max(...Array.from({ length: 100 }, (_, i) => spring(i / 100, 7, 10)));
    expect(peak).toBeGreaterThan(1.03);
    expect(peak).toBeLessThan(1.15); // Gelee, kein Flummi
  });
});
