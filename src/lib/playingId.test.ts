// Tests für die ID des laufenden Videos (extension/firefox/playingId.js).
import { beforeAll, describe, expect, it } from "vitest";

let pick: (candidates: { player?: unknown; queue?: unknown; url?: unknown }) => string | null;

beforeAll(async () => {
  // @ts-expect-error – normales Browser-Skript ohne export, es legt PrismaPlayingId auf globalThis ab.
  await import("../../extension/firefox/playingId.js");
  pick = (globalThis as unknown as { PrismaPlayingId: { pick: typeof pick } }).PrismaPlayingId.pick;
});

describe("ID des laufenden Videos", () => {
  it("nimmt zuerst, was der Player wirklich spielt", () => {
    expect(pick({ player: "Ljr2wMSBHqU", queue: "aaaaaaaaaaa", url: "bbbbbbbbbbb" })).toBe("Ljr2wMSBHqU");
  });

  it("findet die ID auch ohne ?v= in der Adresse (beim Stöbern in YT Music)", () => {
    expect(pick({ player: null, queue: "Ljr2wMSBHqU", url: null })).toBe("Ljr2wMSBHqU");
  });

  it("fällt zuletzt auf die Adresszeile zurück", () => {
    expect(pick({ url: "Ljr2wMSBHqU" })).toBe("Ljr2wMSBHqU");
  });

  it("überspringt Unsinn", () => {
    expect(pick({ player: "", queue: 42, url: "zu-kurz" })).toBeNull();
    expect(pick({ player: "<script>xx>", url: "Ljr2wMSBHqU" })).toBe("Ljr2wMSBHqU");
  });
});
