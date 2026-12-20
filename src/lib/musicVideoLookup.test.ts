import { describe, expect, it, vi } from "vitest";
import { findMusicVideos, rankFrom, searchQuery } from "./musicVideoLookup";

const track = { title: "Never Gonna Give You Up (Remastered 2022)", artist: "Rick Astley", durationMs: 213_000 };
const raw = [
  { id: "cover", type: "MUSIC_VIDEO_TYPE_UGC", title: "Never Gonna Give You Up (Cover)", byline: "Fan • 10 Aufrufe • 3:33" },
  { id: "dQw4w9WgXcQ", type: "MUSIC_VIDEO_TYPE_OMV", title: "Never Gonna Give You Up", byline: "Rick Astley • 1,8 Mrd. Aufrufe • 3:34" },
  { id: "remaster", type: "MUSIC_VIDEO_TYPE_OMV", title: "Never Gonna Give You Up (4K)", byline: "Rick Astley • 5 Mio. Aufrufe • 3:35" },
];

describe("Musikvideo für andere Apps", () => {
  it("sucht wie die Erweiterung ohne Zusätze im Titel", () => {
    expect(searchQuery(track)).toBe("Rick Astley Never Gonna Give You Up");
  });

  it("nimmt das offizielle Video, nicht das Cover – weitere passende als Ersatz dahinter", () => {
    expect(rankFrom(track, raw)).toEqual(["dQw4w9WgXcQ", "remaster"]);
  });

  it("merkt sich das Ergebnis pro Lied, auch „nichts gefunden“", async () => {
    const search = vi.fn(async () => raw);
    const other = { ...track, title: "Together Forever", durationMs: 205_000 - 25_000 };
    expect(await findMusicVideos(other, search)).toEqual([]);
    expect(await findMusicVideos(other, search)).toEqual([]);
    expect(search).toHaveBeenCalledTimes(1);
  });
});
