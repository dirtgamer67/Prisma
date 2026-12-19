import { describe, expect, it } from "vitest";
import { morphCss, morphIn, morphOut, springIn } from "./morph";

const size = { width: 300, height: 400, anchor: 250, radius: 18 };

describe("Glas-Morph", () => {
  it("öffnen: startet als kleiner Tropfen über dem Knopf, ohne Inhalt", () => {
    const b = morphIn(size, 0);
    expect(b.content).toBe(0);
    expect(300 - b.left - b.right).toBeLessThan(25); // schmal
    expect(b.bottom).toBe(0); // sitzt unten am Panel (= am Balken)
    expect(b.left + (300 - b.left - b.right) / 2).toBeCloseTo(250, 0); // über dem Knopf
  });
  it("öffnen: Inhalt erst, wenn die Form fast fertig ist; Ende = ganzes Panel", () => {
    expect(morphIn(size, 0.4).content).toBe(0);
    expect(morphIn(size, 1)).toEqual({ top: 0, right: 0, bottom: 0, left: 0, radius: 18, content: 1, detach: 1, lift: 0, scaleX: 1, scaleY: 1 });
  });
  it("schließen: Inhalt zuerst weg, Form endet als Tropfen über dem Knopf", () => {
    expect(morphOut(size, 0.3).content).toBe(0);
    const end = morphOut(size, 0.999);
    expect(300 - end.left - end.right).toBeLessThan(25);
    expect(end.left + (300 - end.left - end.right) / 2).toBeCloseTo(250, 0);
  });
  it("Gelee: schwingt über die Endgröße hinaus und landet genau", () => {
    const tall = Math.max(...Array.from({ length: 100 }, (_, i) => morphIn(size, i / 100).scaleY));
    expect(tall).toBeGreaterThan(1.05);
    expect(tall).toBeLessThan(1.2);
    expect(springIn(1, 0.52, 7.2)).toBe(1);
    expect(springIn(0.001, 0.52, 7.2)).toBeLessThan(0.001); // startet ohne Ruck
  });
  it("CSS", () => {
    expect(morphCss({ top: 1, right: 2, bottom: 3, left: 4, radius: 5, content: 0.5, detach: 0, lift: 0, scaleX: 1, scaleY: 1 })).toBe(
      "clip-path: inset(1px 2px 3px 4px round 5px); --content-o: 0.5;",
    );
  });
});
