import { describe, expect, it } from "vitest";
import { createGlassFollow } from "./glassFollow";

function setup() {
  let time = 0;
  const frames: (() => void)[] = [];
  const sent: boolean[] = [];
  let resolve: (() => void) | null = null;
  const follow = createGlassFollow(
    (animating) => {
      sent.push(animating);
      return animating ? new Promise<void>((r) => (resolve = r)) : Promise.resolve();
    },
    () => time,
    (cb) => frames.push(cb),
  );
  const tick = async (ms: number) => {
    time += ms;
    frames.shift()?.();
    await Promise.resolve();
  };
  return { follow, sent, tick, answer: async () => { resolve?.(); resolve = null; await Promise.resolve(); await Promise.resolve(); } };
}

describe("Glas folgt der Blase", () => {
  it("meldet pro Bild, aber nie, solange die letzte Meldung unterwegs ist", async () => {
    const s = setup();
    s.follow.follow(100);
    await s.tick(16);
    await s.tick(16); // Antwort fehlt noch → keine zweite Meldung
    expect(s.sent).toEqual([true]);
    await s.answer();
    await s.tick(16);
    expect(s.sent).toEqual([true, true]);
  });

  it("schickt am Ende eine Schlussmeldung ohne Animation", async () => {
    const s = setup();
    s.follow.follow(30);
    await s.tick(16);
    await s.answer();
    await s.tick(20);
    expect(s.sent.at(-1)).toBe(false);
  });
});
