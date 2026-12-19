import { describe, expect, it } from "vitest";
import { describeDuration, formatTimer, remainingNow } from "./timerFormat";

describe("Timer-Anzeige", () => {
  it("formatiert Minuten und Stunden", () => {
    expect(formatTimer(272_000)).toBe("4:32");
    expect(formatTimer(3_723_000)).toBe("1:02:03");
    expect(formatTimer(200)).toBe("0:01");
    expect(formatTimer(0)).toBe("0:00");
    expect(formatTimer(-5)).toBe("0:00");
  });

  it("Restzeit aus dem Ende, solange er läuft", () => {
    expect(remainingNow({ remainingMs: 9, running: true, endsAtMs: 10_000 }, 4_000)).toBe(6_000);
    expect(remainingNow({ remainingMs: 9, running: false, endsAtMs: null }, 4_000)).toBe(9);
    expect(remainingNow({ remainingMs: 9, running: true, endsAtMs: 1_000 }, 4_000)).toBe(0);
  });

  it("beschreibt die Länge", () => {
    expect(describeDuration(300_000)).toBe("5 min");
    expect(describeDuration(5_400_000)).toBe("1 h 30 min");
    expect(describeDuration(3_600_000)).toBe("1 h");
    expect(describeDuration(30_000)).toBe("30 s");
  });
});
