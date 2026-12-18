import { describe, expect, it } from "vitest";
import { shapeLevel } from "./dockPulse";

describe("shapeLevel", () => {
  it("begrenzt auf 0..1 und dämpft leise Werte", () => {
    expect(shapeLevel(-1)).toBe("0.000");
    expect(shapeLevel(2)).toBe("1.000");
    expect(Number(shapeLevel(0.5))).toBeLessThan(0.5);
    expect(Number(shapeLevel(0.9))).toBeGreaterThan(Number(shapeLevel(0.5)));
  });
});
