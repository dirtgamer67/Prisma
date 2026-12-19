import { describe, expect, it } from "vitest";
import { bubbleIn, bubbleOut, frameCss, PULL_PX, RISE_PX, riseIn, spring } from "./bubble";

describe("Blasen-Übergang", () => {
  it("Feder startet bei 0, endet genau bei 1 und schwingt dazwischen über 1", () => {
    expect(spring(0, 7, 10)).toBe(0);
    expect(spring(1, 7, 10)).toBe(1);
    const peak = Math.max(...Array.from({ length: 100 }, (_, i) => spring(i / 100, 7, 10)));
    expect(peak).toBeGreaterThan(1.03);
    expect(peak).toBeLessThan(1.15); // Gelee, kein Flummi
  });

  it("öffnen: kleiner Tropfen am Balken → volle Größe an der Endposition", () => {
    const start = bubbleIn(0);
    expect(start.scaleX).toBeCloseTo(0.3);
    expect(start.scaleY).toBeCloseTo(0.2);
    expect(start.y).toBe(RISE_PX);
    expect(start.opacity).toBe(0);
    expect(bubbleIn(1)).toEqual({ scaleX: 1, scaleY: 1, y: 0, opacity: 1 });
  });

  it("wird über das Ziel hinausgezogen und kommt ohne Sprung zur Ruhe", () => {
    const ys = Array.from({ length: 201 }, (_, i) => riseIn(i / 200));
    expect(Math.min(...ys)).toBeLessThan(-PULL_PX * 0.9);
    for (let i = 1; i < ys.length; i++) expect(Math.abs(ys[i] - ys[i - 1])).toBeLessThan(2.5);
    expect(Math.abs(ys[200])).toBeLessThan(0.01);
  });

  it("Höhe und Breite schwingen versetzt (gestreckt, dann gestaucht)", () => {
    const early = bubbleIn(0.25);
    expect(early.scaleY).toBeGreaterThan(early.scaleX); // erst in die Höhe
  });

  it("schließen: endet als Tropfen unten, beginnt unverändert", () => {
    expect(bubbleOut(1)).toEqual({ scaleX: 1, scaleY: 1, y: 0, opacity: 1 });
    const end = bubbleOut(0);
    expect(end.opacity).toBe(0);
    expect(end.y).toBe(RISE_PX);
    expect(end.scaleY).toBeLessThan(end.scaleX);
  });

  it("CSS nur mit transform und opacity", () => {
    expect(frameCss({ scaleX: 0.5, scaleY: 0.25, y: 3.14159, opacity: 1 })).toBe("opacity: 1; transform: translateY(3.142px) scale(0.5, 0.25);");
  });
});
