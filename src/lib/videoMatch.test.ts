// Tests für die Musikvideo-Suche der Firefox-Erweiterung (extension/firefox/videoMatch.js).
// Die Datei ist ein normales Browser-Skript und legt ihre Funktionen auf globalThis ab.
import { beforeAll, describe, expect, it } from "vitest";

interface Candidate {
  id: string;
  type: string;
  title: string;
  byline: string;
  durationMs: number | null;
}
interface VideoMatch {
  mainArtist(artist: string): string;
  parseViews(byline: string): number;
  cleanTitle(title: string): string;
  parseLength(text: string): number | null;
  pickMusicVideo(track: { title: string; artist: string; durationMs: number | null }, candidates: Candidate[]): string | null;
}

let match: VideoMatch;
beforeAll(async () => {
  // @ts-expect-error – normales Browser-Skript ohne export, es legt PrismaVideoMatch auf globalThis ab.
  await import("../../extension/firefox/videoMatch.js");
  match = (globalThis as unknown as { PrismaVideoMatch: VideoMatch }).PrismaVideoMatch;
});

const OMV = "MUSIC_VIDEO_TYPE_OMV";
const UGC = "MUSIC_VIDEO_TYPE_UGC";
const video = (id: string, title: string, byline: string, durationMs: number | null, type = OMV): Candidate => ({
  id,
  type,
  title,
  byline,
  durationMs,
});

describe("Musikvideo zum Lied finden", () => {
  it("nimmt das offizielle Video mit passendem Titel, Interpret und Länge", () => {
    const candidates = [
      video("fan", "Never Gonna Give You Up (Cover)", "Irgendwer", 214_000, UGC),
      video("rick", "Never Gonna Give You Up", "Rick Astley • 1,8 Mrd. Aufrufe • 3:34", 214_000),
    ];
    const track = { title: "Never Gonna Give You Up", artist: "Rick Astley", durationMs: 213_000 };
    expect(match.pickMusicVideo(track, candidates)).toBe("rick");
  });

  it("findet japanische Titel und den ersten von mehreren Interpreten", () => {
    const candidates = [video("bad", "バッドエンド症候群 - Bad end syndrome", "夜未アガリ • 33.733 Aufrufe • 3:27", 207_000)];
    const track = { title: "バッドエンド症候群 (feat. 重音テト)", artist: "夜未アガリ und 重音テト", durationMs: 207_000 };
    expect(match.pickMusicVideo(track, candidates)).toBe("bad");
    const mikan = [video("mk", "バグチュ - Baguchu (feat. Ci flower)", "Mikan • 314.325 Aufrufe • 1:45", 105_000)];
    expect(match.pickMusicVideo({ title: "バグチュ - Baguchu (feat. Ci flower)", artist: "Mikan", durationMs: 105_000 }, mikan)).toBe("mk");
  });

  it("nimmt offizielle Videos mit längerem Intro (bis 30 s), aber keine ganz andere Fassung", () => {
    const official = video("mv", "M@GICAL CURE! LOVE SHOT!", "SAWTOWNE • 46 Mio. Aufrufe • 3:38", 218_000);
    const track = { title: "M@GICAL CURE! LOVE SHOT! (feat. Hatsune Miku)", artist: "SAWTOWNE, Hatsune Miku", durationMs: 201_000 };
    expect(match.pickMusicVideo(track, [official])).toBe("mv");
    expect(match.pickMusicVideo({ ...track, durationMs: 160_000 }, [official])).toBeNull();
  });

  it("nimmt bei Titel in anderer Schrift das Video vom selben Interpreten mit gleicher Länge", () => {
    const candidates = [
      video("fan", "Superfusion (nightcore)", "CHAOS DIZZY! ☆", 150_000, UGC),
      video("omv", "スーパーフュージョン「初音ミク」- Maiku Tachibana", "Maiku Tachibana • 864.060 Aufrufe • 2:30", 150_000),
    ];
    const track = { title: "Superfusion", artist: "Maiku Tachibana", durationMs: 151_000 };
    expect(match.pickMusicVideo(track, candidates)).toBe("omv");
    // anderes Lied desselben Interpreten (andere Länge) wird nicht genommen
    expect(match.pickMusicVideo({ ...track, durationMs: 200_000 }, candidates)).toBeNull();
  });

  it("findet das Video auch beim zweiten Interpreten (Kanal ohne Zusatz)", () => {
    const candidates = [video("yamero", "INTERNET YAMERO (feat. KOTOKO)", "Aiobahn • 66 Mio. Aufrufe • 4:05", 245_000)];
    const track = { title: "INTERNET YAMERO", artist: "NEEDY GIRL OVERDOSE, KOTOKO und Aiobahn +81", durationMs: 242_000 };
    expect(match.pickMusicVideo(track, candidates)).toBe("yamero");
  });

  it("nimmt ein sehr beliebtes Label-Video mit genau gleichem Titel, aber keine Cover", () => {
    const track = { title: "きゅびびびびずむ - Cubibibibism", artist: "OMGkawaiiAngel, NEEDY GIRL OVERDOSE", durationMs: 204_000 };
    const label = video("wss", "きゅびびびびずむ", "WSS playground • 18 Mio. Aufrufe • 3:24", 204_000, UGC);
    expect(match.pickMusicVideo(track, [label])).toBe("wss");
    // nicht das erste Ergebnis oder zu wenig Aufrufe → kein Video
    expect(match.pickMusicVideo(track, [video("x", "Cubism", "A • 5 Mio. Aufrufe • 2:28", 148_000, UGC), label])).toBeNull();
    expect(match.pickMusicVideo(track, [{ ...label, byline: "Fan • 12.226 Aufrufe • 3:24" }])).toBeNull();
    // Cover mit Zusatz im Titel → nie
    const cover = video("cover", "きゅびびびびずむ 歌ってみた", "Fan • 3 Mio. Aufrufe • 3:24", 204_000, UGC);
    expect(match.pickMusicVideo(track, [cover])).toBeNull();
  });

  it("lehnt Fan-Videos, fremde Interpreten und stark andere Längen ab", () => {
    const track = { title: "Walk", artist: "Aruku Shika", durationMs: 277_000 };
    expect(match.pickMusicVideo(track, [video("ugc", "Walk (Cover)", "Fan • 2 Mio. Aufrufe", 277_000, UGC)])).toBeNull();
    expect(match.pickMusicVideo(track, [video("own", "Walk", "Aruku Shika • 900 Aufrufe", 277_000, UGC)])).toBe("own");
    expect(match.pickMusicVideo(track, [video("other", "Walk", "Yorushika", 277_000)])).toBeNull();
    expect(match.pickMusicVideo(track, [video("long", "Walk", "Aruku Shika", 340_000)])).toBeNull();
  });

  it("liest Längen und Interpreten", () => {
    expect(match.parseLength("3:34")).toBe(214_000);
    expect(match.parseLength("1:02:03")).toBe(3_723_000);
    expect(match.parseLength("live")).toBeNull();
    expect(match.mainArtist("Mikan feat. Ci flower")).toBe("Mikan");
    expect(match.mainArtist("A & B")).toBe("A");
    expect(match.cleanTitle("Lied (feat. X) [Live]")).toBe("Lied");
    expect(match.parseViews("WSS • 18 Mio. Aufrufe • 3:24")).toBe(18_000_000);
    expect(match.parseViews("2,3 Mrd. Aufrufe")).toBe(2_300_000_000);
    expect(match.parseViews("12.226 Aufrufe")).toBe(0);
  });
});
