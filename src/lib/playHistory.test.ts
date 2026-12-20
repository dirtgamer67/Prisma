import { describe, expect, it } from "vitest";
import { HISTORY_SIZE, historyItems, recordTrack, type HistoryTrack } from "./playHistory";
import type { MediaInfo } from "./types";

function song(title: string, cover: string | null = null): MediaInfo {
  return {
    source: "Spotify.exe", title, artist: "Band", album: "", playing: true, positionMs: 0, positionAtMs: 0,
    durationMs: 200_000, canNext: true, canPrevious: true, cover, videoId: null, shuffle: null, repeat: null,
    musicVideoId: null, nextMusicVideoId: null,
  };
}

describe("Verlauf für Apps ohne Warteschlange", () => {
  it("laufendes Lied oben, zuletzt gespielte darunter – jedes nur einmal", () => {
    let history: HistoryTrack[] = [];
    for (const title of ["A", "B", "C", "A"]) history = recordTrack(history, song(title));
    expect(history.map((t) => t.title)).toEqual(["A", "C", "B"]);
    const items = historyItems(history, song("A"));
    expect(items.map((i) => i.current)).toEqual([true, false, false]);
  });

  it("trägt das später gelieferte Cover nach, ohne neuen Eintrag", () => {
    let history = recordTrack([], song("A"));
    history = recordTrack(history, song("A", "data:image/png;base64,xx"));
    expect(history).toHaveLength(1);
    expect(history[0].cover).toBe("data:image/png;base64,xx");
  });

  it("hält die Liste kurz und ignoriert leere Meldungen", () => {
    let history: HistoryTrack[] = [];
    for (let i = 0; i < 20; i++) history = recordTrack(history, song(`Lied ${i}`));
    expect(history).toHaveLength(HISTORY_SIZE);
    expect(recordTrack(history, null)).toBe(history);
    expect(recordTrack(history, song("  "))).toBe(history);
  });

  it("markiert nichts als laufend, wenn gerade nichts spielt", () => {
    const history = recordTrack([], song("A"));
    expect(historyItems(history, null)[0].current).toBe(false);
  });
});
