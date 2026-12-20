import { describe, expect, it } from "vitest";
import { calculate, formatNumber } from "./calc";
import { best, score } from "./rank";
import { buildResults, isGame } from "./results";
import { convert } from "./units";
import type { SearchEntry } from "../types";

describe("calculate", () => {
  it("rechnet mit Punkt vor Strich, Klammern, Potenzen und Komma", () => {
    expect(calculate("2+3*4")).toBe(14);
    expect(calculate("(2+3)*4")).toBe(20);
    expect(calculate("2^3^2")).toBe(512);
    expect(calculate("1,5 x 2")).toBe(3);
    expect(calculate("-3 + 10 ÷ 4")).toBe(-0.5);
  });
  it("ist keine Rechnung bei Wörtern, einzelnen Zahlen oder Fehlern", () => {
    expect(calculate("firefox")).toBeNull();
    expect(calculate("42")).toBeNull();
    expect(calculate("2+")).toBeNull();
    expect(calculate("(2+3")).toBeNull();
    expect(calculate("1/0")).toBeNull();
  });
  it("formatiert deutsch und ohne Rundungsfehler", () => {
    expect(formatNumber(0.1 + 0.2)).toBe("0,3");
    expect(formatNumber(1234567.5)).toBe("1.234.567,5");
  });
});

describe("convert", () => {
  it("rechnet Längen, Daten und Temperaturen um", () => {
    expect(convert("5 km in m")).toEqual({ value: 5000, unit: "m" });
    expect(convert("2 GB to MB")).toEqual({ value: 2000, unit: "MB" });
    expect(convert("100 °C in F")).toEqual({ value: 212, unit: "°F" });
    expect(convert("0 c in k")?.value).toBeCloseTo(273.15);
    expect(convert("1 mi in km")?.value).toBeCloseTo(1.609344);
  });
  it("lehnt unpassende Einheiten und Text ab", () => {
    expect(convert("5 km in kg")).toBeNull();
    expect(convert("5 äpfel in birnen")).toBeNull();
    expect(convert("hallo welt")).toBeNull();
  });
});

describe("score / best", () => {
  it("Anfang schlägt Wortanfang schlägt Mitte schlägt verstreute Buchstaben", () => {
    const start = score("Firefox", "fire")!;
    const word = score("Mozilla Firefox", "fire")!;
    const middle = score("Bonfire", "fire")!;
    const scattered = score("Firefox", "ffx")!;
    expect(start).toBeGreaterThan(word);
    expect(word).toBeGreaterThan(middle);
    expect(middle).toBeGreaterThan(scattered);
  });
  it("findet Anfangsbuchstaben und ignoriert Akzente", () => {
    expect(score("Visual Studio Code", "vsc")).not.toBeNull();
    expect(score("Café", "cafe")).toBe(1000);
    expect(score("Steam", "xyz")).toBeNull();
    expect(score("File Explorer", "fire")).toBeNull();
    expect(score("Security Configuration Management", "fire")).toBeNull();
  });
  it("best sortiert und begrenzt", () => {
    expect(best(["Steam", "Steam Support Center", "Bluestacks"], "st", (x) => x, 2)).toEqual(["Steam", "Steam Support Center"]);
  });
});

describe("buildResults", () => {
  const entries: SearchEntry[] = [
    { name: "Firefox", path: "f.lnk", kind: "app", folder: null },
    { name: "firefox-notes.txt", path: "C:\\n.txt", kind: "file", folder: "C:\\Docs" },
  ];
  it("Apps vor Dateien, Websuche zuletzt", () => {
    expect(buildResults("fire", entries).map((r) => r.kind)).toEqual(["app", "file", "web"]);
  });
  it("Rechnung steht ganz oben", () => {
    const [first] = buildResults("12*3", entries);
    expect(first).toMatchObject({ kind: "answer", title: "36" });
  });
  it("leere Suche = keine Ergebnisse", () => {
    expect(buildResults("  ", entries)).toEqual([]);
  });
});

describe("Apps und Spiele aus „Alle Apps“", () => {
  it("Steam-/Epic-Spiele heißen „Spiel“, Store-Apps „App“ – vor den Dateien", () => {
    expect(isGame("shell:AppsFolder\\steam://rungameid/1030300")).toBe(true);
    expect(isGame("com.epicgames.launcher://apps/abc?action=launch")).toBe(true);
    expect(isGame("shell:AppsFolder\\5319275A.WhatsAppDesktop_cv1g1gvanyjgm!App")).toBe(false);
    const entries: SearchEntry[] = [
      { name: "Hollow Knight Notizen.txt", path: "C:\\Users\\x\\Documents\\Hollow Knight Notizen.txt", kind: "file", folder: null },
      { name: "Hollow Knight", path: "shell:AppsFolder\\steam://rungameid/367520", kind: "app", folder: null },
    ];
    const results = buildResults("hollow", entries);
    expect(results.map((r) => r.subtitle).slice(0, 1)).toEqual(["Spiel"]);
    expect(results.map((r) => r.kind)).toEqual(["app", "file", "web"]);
  });
});

describe("Jarvis in der Suche", () => {
  it("„Jarvis, …“ steht ganz oben, sonst vor der Websuche; ohne Jarvis gar nicht", () => {
    expect(buildResults("Jarvis, wie wird das Wetter", [], true)[0]).toMatchObject({ kind: "jarvis", text: "wie wird das Wetter" });
    const kinds = buildResults("wetter morgen", [], true).map((r) => r.kind);
    expect(kinds.slice(-2)).toEqual(["jarvis", "web"]);
    expect(buildResults("wetter morgen", []).some((r) => r.kind === "jarvis")).toBe(false);
  });
});
