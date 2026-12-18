import { describe, expect, it } from "vitest";
import { INTRO_STEPS, OUTRO_MS, OUTRO_STEPS } from "./sceneIntro";

const ALL_LAYERS = ["backdrop", "clock", "glow", "lyrics", "queue"];

describe("Animationen des Musik-Modus", () => {
  it("animieren jede Ebene genau einmal", () => {
    for (const steps of [INTRO_STEPS, OUTRO_STEPS]) {
      expect(steps.map((s) => s.layer).sort()).toEqual(ALL_LAYERS);
    }
  });

  it("Start ist gemütlich, aber nach spätestens 3 s fertig", () => {
    const total = Math.max(...INTRO_STEPS.map((s) => s.delay + s.duration));
    expect(total).toBeGreaterThanOrEqual(2000);
    expect(total).toBeLessThanOrEqual(3000);
  });

  it("Schluss ist kürzer als der Start und kürzer als Rusts Sicherheitsnetz (2,5 s)", () => {
    expect(OUTRO_MS).toBeLessThan(2500);
    expect(OUTRO_MS).toBeLessThan(Math.max(...INTRO_STEPS.map((s) => s.delay + s.duration)));
  });

  it("Schluss blendet den Hintergrund zuletzt aus", () => {
    const start = (layer: string) => OUTRO_STEPS.find((s) => s.layer === layer)?.delay ?? 0;
    expect(start("backdrop")).toBeGreaterThan(start("lyrics"));
  });

  it("Anfangszustände sind unsichtbar", () => {
    for (const step of INTRO_STEPS) expect(step.hidden.opacity).toBe(0);
  });
});

describe("Flüssigkeit", () => {
  it("animiert nur Durchsichtigkeit und Bewegung, keine teuren Filter", () => {
    for (const step of [...INTRO_STEPS, ...OUTRO_STEPS]) {
      for (const frame of [step.hidden, step.peak].filter(Boolean)) {
        expect(frame).not.toHaveProperty("filter");
      }
    }
  });
});
