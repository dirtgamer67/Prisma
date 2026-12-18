import { describe, expect, it } from "vitest";
import { lineAt, msUntilNext, offsetKey, parseLrc, shiftLines } from "./lyrics";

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

describe("Songtext-Versatz", () => {
  const lines = [
    { timeMs: 2750, text: "UNO" },
    { timeMs: 11860, text: "おやぁ？" },
  ];

  it("schiebt alle Zeilen später (positiv) oder früher (negativ)", () => {
    expect(shiftLines(lines, 500).map((l) => l.timeMs)).toEqual([3250, 12360]);
    expect(shiftLines(lines, -1000).map((l) => l.timeMs)).toEqual([1750, 10860]);
  });

  it("geht nie vor den Liedanfang und lässt ohne Versatz alles gleich", () => {
    expect(shiftLines(lines, -5000)[0].timeMs).toBe(0);
    expect(shiftLines(lines, 0)).toBe(lines);
  });

  it("merkt sich den Versatz pro Video, sonst pro Interpret + Titel", () => {
    expect(offsetKey({ videoId: "Ljr2wMSBHqU", artist: "a", title: "b" })).toBe("Ljr2wMSBHqU");
    expect(offsetKey({ videoId: null, artist: "a", title: "b" })).toBe("a\u001fb");
  });
});
