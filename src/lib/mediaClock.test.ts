import { describe, expect, it } from "vitest";
import { formatTime, positionAt } from "./mediaClock";
import type { MediaInfo } from "./types";

const base: MediaInfo = {
  source: "app",
  title: "Lied",
  artist: "Band",
  album: "",
  playing: true,
  positionMs: 10_000,
  positionAtMs: 1_000_000,
  durationMs: 200_000,
  canNext: true,
  canPrevious: true,
  cover: null,
  videoId: null,
  musicVideoId: null,
  nextMusicVideoId: null,
  shuffle: null,
  repeat: null,
};

describe("positionAt", () => {
  it("rechnet beim Abspielen mit der Uhr weiter", () => {
    expect(positionAt(base, 1_002_500)).toBe(12_500);
  });

  it("bleibt bei Pause stehen", () => {
    expect(positionAt({ ...base, playing: false }, 1_050_000)).toBe(10_000);
  });

  it("geht nicht über das Liedende hinaus", () => {
    expect(positionAt(base, 9_000_000)).toBe(200_000);
  });

  it("liefert null ohne Zeitleiste", () => {
    expect(positionAt({ ...base, positionMs: null, positionAtMs: null }, 1_000_000)).toBeNull();
  });
});

describe("formatTime", () => {
  it("zeigt Minuten und zweistellige Sekunden", () => {
    expect(formatTime(65_000)).toBe("1:05");
    expect(formatTime(0)).toBe("0:00");
    expect(formatTime(-3)).toBe("0:00");
  });
});
