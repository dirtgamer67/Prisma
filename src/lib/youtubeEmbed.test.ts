import { describe, expect, it } from "vitest";
import { EMPTY_REPORT, PAUSED, PLAYING, embedUrl, readMessage, videoTimeAt } from "./youtubeEmbed";

describe("YouTube-Player im iframe", () => {
  it("liest Position, Messzeit, Tempo und Zustand aus infoDelivery", () => {
    const data = JSON.stringify({
      event: "infoDelivery",
      info: { currentTime: 61.3, currentTimeLastUpdated_: 1_000.5, playbackRate: 1.05, playerState: PLAYING },
    });
    const result = readMessage(EMPTY_REPORT, data, 0);
    expect(result).toEqual({
      kind: "report",
      report: { videoId: null, timeS: 61.3, atMs: 1_000_500, rate: 1.05, state: PLAYING },
    });
  });

  it("behält Bekanntes, wenn nur ein Teil gemeldet wird", () => {
    const before = { ...EMPTY_REPORT, timeS: 5, atMs: 100, state: PLAYING };
    const result = readMessage(before, JSON.stringify({ event: "infoDelivery", info: { playerState: PAUSED } }), 0);
    expect(result).toEqual({ kind: "report", report: { ...before, state: PAUSED } });
  });

  it("erkennt Fehler (z. B. Einbetten verboten) und ignoriert Fremdes", () => {
    expect(readMessage(EMPTY_REPORT, JSON.stringify({ event: "onError", info: 150 }), 0)).toEqual({ kind: "error", code: 150 });
    expect(readMessage(EMPTY_REPORT, "kein json", 0)).toEqual({ kind: "other" });
    expect(readMessage(EMPTY_REPORT, JSON.stringify({ event: "apiInfoDelivery" }), 0)).toEqual({ kind: "other" });
  });

  it("rechnet die Videoposition nur beim Abspielen weiter", () => {
    const playing = { ...EMPTY_REPORT, timeS: 10, atMs: 1_000, rate: 1.05, state: PLAYING };
    expect(videoTimeAt(playing, 3_000)).toBeCloseTo(12.1);
    expect(videoTimeAt({ ...playing, state: PAUSED }, 3_000)).toBe(10);
  });

  it("baut eine stumme Player-Adresse ohne Bedienelemente", () => {
    const url = new URL(embedUrl("dQw4w9WgXcQ", 12.7, "http://tauri.localhost"));
    expect(url.pathname).toBe("/embed/dQw4w9WgXcQ");
    expect(url.searchParams.get("mute")).toBe("1");
    expect(url.searchParams.get("controls")).toBe("0");
    expect(url.searchParams.get("start")).toBe("12");
    expect(url.searchParams.get("origin")).toBe("http://tauri.localhost");
  });
});
