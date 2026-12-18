// Tests für das Lesen der YT-Music-Songtexte (extension/firefox/ytLyrics.js).
// Die Datei ist ein normales Browser-Skript und legt ihre Funktionen auf globalThis ab.
import { beforeAll, describe, expect, it } from "vitest";
import { parseLrc } from "./lyrics";

interface ReadResult {
  synced: string | null;
  plain: string | null;
  source: string | null;
}
interface YtLyrics {
  lrcTime(ms: number | string): string;
  readTimedLyrics(page: unknown): ReadResult | null;
}

let yt: YtLyrics;
beforeAll(async () => {
  // @ts-expect-error – normales Browser-Skript ohne export, es legt PrismaYtLyrics auf globalThis ab.
  await import("../../extension/firefox/ytLyrics.js");
  yt = (globalThis as unknown as { PrismaYtLyrics: YtLyrics }).PrismaYtLyrics;
});

const cue = (text: string, start: string) => ({
  lyricLine: text,
  cueRange: { startTimeMilliseconds: start, endTimeMilliseconds: "0", metadata: { id: "0" } },
});
/** So verschachtelt antwortet YT Music (gekürzt). */
const page = (lines: unknown[], source = "Quelle: Musixmatch") => ({
  contents: { elementRenderer: { newElement: { type: { componentType: { model: {
    timedLyricsModel: { lyricsData: { timedLyricsData: lines, sourceMessage: source } },
  } } } } } },
});

describe("Songtext von YT Music", () => {
  it("macht aus Zeitstempeln pro Zeile LRC-Text, den Prisma schon versteht", () => {
    const result = yt.readTimedLyrics(page([cue("♪", "0"), cue("インターネット・エンジェル", "2830"), cue("Zeile", "83450")]));
    expect(result?.source).toBe("Musixmatch");
    expect(result?.synced).toBe("[00:00.00]♪\n[00:02.83]インターネット・エンジェル\n[01:23.45]Zeile");
    expect(parseLrc(result?.synced ?? "").map((line) => line.timeMs)).toEqual([0, 2830, 83450]);
    expect(result?.plain).toBe("♪\nインターネット・エンジェル\nZeile");
  });

  it("liefert ohne Zeitstempel (LyricFind) nur den Text", () => {
    const result = yt.readTimedLyrics(page([{ lyricLine: "How long" }, { lyricLine: "How much" }], "Quelle: LyricFind"));
    expect(result).toEqual({ synced: null, plain: "How long\nHow much", source: "LyricFind" });
  });

  it("gibt null zurück, wenn es keinen Songtext gibt", () => {
    expect(yt.readTimedLyrics({ contents: {} })).toBeNull();
    expect(yt.readTimedLyrics(page([]))).toBeNull();
  });

  it("rechnet Millisekunden in LRC-Zeit um", () => {
    expect(yt.lrcTime(0)).toBe("00:00.00");
    expect(yt.lrcTime("61005")).toBe("01:01.01");
    expect(yt.lrcTime(3_599_990)).toBe("59:59.99");
  });
});
