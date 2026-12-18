// Tests für die Warteschlange der Firefox-Erweiterung (extension/firefox/queue.js).
import { beforeAll, describe, expect, it } from "vitest";

interface Item {
  videoId: string;
  title: string;
  artist: string;
  thumbnail: string | null;
  current: boolean;
}
interface Entry {
  group: unknown;
  selected: boolean;
  data: unknown;
}
let upcoming: (entries: Entry[], max?: number, playingId?: string | null) => Item[];

beforeAll(async () => {
  // @ts-expect-error – normales Browser-Skript ohne export, es legt PrismaQueue auf globalThis ab.
  await import("../../extension/firefox/queue.js");
  upcoming = (globalThis as unknown as { PrismaQueue: { upcoming: typeof upcoming } }).PrismaQueue.upcoming;
});

const runs = (text: string) => ({ runs: [{ text }] });
const data = (id: string, title = id) => ({
  videoId: id,
  title: runs(title),
  shortBylineText: { runs: [{ text: "A" }, { text: " und " }, { text: "B" }] },
  thumbnail: {
    thumbnails: [
      { url: `https://yt3.googleusercontent.com/${id}=w60`, width: 60 },
      { url: `https://yt3.googleusercontent.com/${id}=w120`, width: 120 },
    ],
  },
});
const entry = (id: string, selected = false, group: unknown = id): Entry => ({ group, selected, data: data(id) });

describe("Warteschlange", () => {
  it("rückt nach dem gespielten Lied nach, auch wenn `selected` noch am alten hängt", () => {
    const list = upcoming([entry("a", true), entry("b"), entry("c")], 8, "b");
    expect(list.map((item) => item.videoId)).toEqual(["b", "c"]);
    expect(list.filter((item) => item.current).map((item) => item.videoId)).toEqual(["b"]);
  });

  it("nimmt `selected`, wenn das gespielte Lied nicht in der Liste steht", () => {
    const list = upcoming([entry("a"), entry("b", true), entry("c")], 8, "fremd");
    expect(list.map((item) => item.videoId)).toEqual(["b", "c"]);
  });

  it("findet das gespielte Lied auch als Video-Fassung in einer Gruppe", () => {
    const group = {};
    const list = upcoming([entry("a", true), entry("song", false, group), entry("video", false, group)], 8, "video");
    expect(list.map((item) => item.videoId)).toEqual(["video"]);
  });

  it("beginnt beim laufenden Lied und nimmt das 120er-Cover", () => {
    const list = upcoming([entry("a"), entry("b", true), entry("c"), entry("d")], 2);
    expect(list.map((item) => item.videoId)).toEqual(["b", "c"]);
    expect(list[0]).toMatchObject({ current: true, artist: "A und B", thumbnail: "https://yt3.googleusercontent.com/b=w120" });
    expect(list[1].current).toBe(false);
  });

  it("zeigt Song- und Video-Fassung nur einmal – die gewählte", () => {
    const group = {};
    const list = upcoming([entry("song", false, group), entry("video", true, group), entry("next")]);
    expect(list.map((item) => item.videoId)).toEqual(["video", "next"]);
  });

  it("fängt vorn an, wenn nichts gewählt ist, und überspringt kaputte Einträge", () => {
    const list = upcoming([{ group: 1, selected: false, data: {} }, entry("a")]);
    expect(list.map((item) => item.videoId)).toEqual(["a"]);
  });
});
