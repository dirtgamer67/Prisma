import { describe, expect, it } from "vitest";
import { step } from "./search/activate";
import { groupByLetter, letterOf } from "./startMenu";

describe("groupByLetter", () => {
  it("gruppiert nach Anfangsbuchstaben, Umlaute zum Grundbuchstaben, Zahlen unter #", () => {
    const groups = groupByLetter(["steam", "Ärger", "7-Zip", "Audacity", "Discord"], (x) => x);
    expect(groups).toEqual([
      { letter: "#", items: ["7-Zip"] },
      { letter: "A", items: ["Ärger", "Audacity"] },
      { letter: "D", items: ["Discord"] },
      { letter: "S", items: ["steam"] },
    ]);
  });
  it("letterOf", () => {
    expect(letterOf("  éclair")).toBe("E");
    expect(letterOf("_x")).toBe("#");
  });
});

describe("step", () => {
  it("läuft rundherum und bleibt bei leerer Liste auf 0", () => {
    expect(step(0, 3, -1)).toBe(2);
    expect(step(2, 3, 1)).toBe(0);
    expect(step(5, 0, 1)).toBe(0);
  });
});
