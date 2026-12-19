// Tests für Position/Länge des laufenden Lieds (extension/firefox/songTime.js).
import { beforeAll, describe, expect, it } from "vitest";

type Input = { playerPosition?: unknown; playerDuration?: unknown; videoPosition?: unknown; videoDuration?: unknown };
let pick: (input: Input) => { positionMs: number; durationMs: number | null };

beforeAll(async () => {
  // @ts-expect-error – normales Browser-Skript ohne export, es legt PrismaSongTime auf globalThis ab.
  await import("../../extension/firefox/songTime.js");
  pick = (globalThis as unknown as { PrismaSongTime: { pick: typeof pick } }).PrismaSongTime.pick;
});

describe("Position und Länge des laufenden Lieds", () => {
  it("lückenlose Wiedergabe: nimmt die Werte pro Lied vom Player, nicht die des <video>", () => {
    // zweites Lied: das <video> zählt seit dem ersten (3:20) weiter und ist „7:05“ lang
    expect(pick({ playerPosition: 12.5, playerDuration: 225, videoPosition: 212.5, videoDuration: 425 })).toEqual({
      positionMs: 12500,
      durationMs: 225000,
    });
  });

  it("ohne Player-Werte das <video>", () => {
    expect(pick({ playerPosition: undefined, videoPosition: 30, videoDuration: 200 })).toEqual({ positionMs: 30000, durationMs: 200000 });
    expect(pick({ playerPosition: 5, playerDuration: 0, videoPosition: 30, videoDuration: NaN })).toEqual({ positionMs: 30000, durationMs: null });
  });

  it("Position nie hinter dem Liedende", () => {
    expect(pick({ playerPosition: 230, playerDuration: 225 }).positionMs).toBe(225000);
  });
});
