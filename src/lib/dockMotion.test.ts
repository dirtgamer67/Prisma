import { describe, expect, it } from "vitest";
import { createDockMotion, stepStrength, type MotionFrame } from "./dockMotion";

describe("stepStrength", () => {
  it("wächst gleichmäßig bis zum Ziel und nicht darüber", () => {
    expect(stepStrength(0, 1, 50, 100)).toBeCloseTo(0.5);
    expect(stepStrength(0.9, 1, 50, 100)).toBe(1);
  });

  it("schrumpft gleichmäßig bis zum Ziel und nicht darunter", () => {
    expect(stepStrength(1, 0, 25, 100)).toBeCloseTo(0.75);
    expect(stepStrength(0.1, 0, 50, 100)).toBe(0);
  });
});

describe("createDockMotion", () => {
  /** Simuliert Bildwechsel: jeder Aufruf von `frame()` führt einen Animationsschritt aus. */
  function setup() {
    const queue: ((time: number) => void)[] = [];
    let time = 0;
    const events: string[] = [];
    let resolveSync: (() => void) | undefined;
    const motion = createDockMotion({
      durationMs: 64,
      sync: (f: MotionFrame) => {
        events.push(`sync ${f.strength.toFixed(2)}`);
        return new Promise<void>((resolve) => (resolveSync = resolve));
      },
      apply: (f: MotionFrame) => events.push(`apply ${f.strength.toFixed(2)}`),
      requestFrame: (cb) => queue.push(cb),
    });
    const frame = () => {
      time += 16;
      queue.shift()?.(time);
    };
    const finishSync = async () => {
      resolveSync?.();
      await new Promise((r) => setTimeout(r, 0));
    };
    return { motion, events, frame, finishSync, queue };
  }

  it("zeichnet erst, nachdem das Glas verschoben wurde", async () => {
    const { motion, events, frame, finishSync } = setup();
    motion.move(10);
    frame();
    expect(events).toEqual(["sync 0.25"]);
    await finishSync();
    expect(events).toEqual(["sync 0.25", "apply 0.25"]);
  });

  it("schläft, wenn sich nichts mehr ändert", async () => {
    const { motion, frame, finishSync, queue } = setup();
    motion.move(10);
    for (let i = 0; i < 6; i++) {
      frame();
      await finishSync();
    }
    frame(); // Stärke ist 1, Maus steht still → keine neue Runde
    expect(queue).toHaveLength(0);
  });
});
