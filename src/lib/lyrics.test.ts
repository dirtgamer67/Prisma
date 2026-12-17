import { describe, expect, it } from "vitest";
import { lineAt, msUntilNext, parseLrc } from "./lyrics";

describe("parseLrc", () => {
  it("liest Zeitstempel mit zwei und drei Nachkommastellen", () => {
    expect(parseLrc("[00:18.83]Erste\n[01:02.5]Zweite\n[01:03.123]Dritte")).toEqual([
      { timeMs: 18_830, text: "Erste" },
      { timeMs: 62_500, text: "Zweite" },
      { timeMs: 63_123, text: "Dritte" },
    ]);
  });

  it("überspringt Kopfzeilen und kennt mehrere Zeitstempel pro Zeile", () => {
    expect(parseLrc("[ar:Band]\n[00:40.00][00:10.00] Refrain \n[00:20.00]")).toEqual([
      { timeMs: 10_000, text: "Refrain" },
      { timeMs: 20_000, text: "" },
      { timeMs: 40_000, text: "Refrain" },
    ]);
  });

  it("ignoriert Zeilen ohne Zeitstempel", () => {
    expect(parseLrc("nur Text\n\r\n")).toEqual([]);
  });
});

describe("lineAt / msUntilNext", () => {
  const lines = parseLrc("[00:01.00]a\n[00:05.00]b\n[00:09.00]c");

  it("findet die aktuelle Zeile", () => {
    expect(lineAt(lines, 500)).toBe(-1);
    expect(lineAt(lines, 1000)).toBe(0);
    expect(lineAt(lines, 8999)).toBe(1);
    expect(lineAt(lines, 60_000)).toBe(2);
  });

  it("rechnet die Wartezeit bis zur nächsten Zeile", () => {
    expect(msUntilNext(lines, 500)).toBe(500);
    expect(msUntilNext(lines, 6000)).toBe(3000);
    expect(msUntilNext(lines, 9000)).toBeNull();
  });
});
