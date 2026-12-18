import { describe, expect, it } from "vitest";
import { INTRO_STEPS } from "./sceneIntro";

describe("Start-Animation des Musik-Modus", () => {
  it("animiert jede Ebene genau einmal", () => {
    const layers = INTRO_STEPS.map((s) => s.layer);
    expect(new Set(layers).size).toBe(layers.length);
    expect([...layers].sort()).toEqual(["backdrop", "clock", "glow", "lyrics", "queue"]);
  });

  it("ist nach spätestens 2 s fertig", () => {
    for (const step of INTRO_STEPS) expect(step.delay + step.duration).toBeLessThanOrEqual(2000);
  });

  it("endet überall im normalen Zustand", () => {
    for (const step of INTRO_STEPS) {
      const last = step.keyframes[step.keyframes.length - 1];
      if ("opacity" in last) expect(last.opacity).toBe(1);
      if ("transform" in last) expect(["none", "scale(1)"]).toContain(last.transform);
    }
  });
});
