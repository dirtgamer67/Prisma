import { describe, expect, it } from "vitest";
import { createDriftStats, MAX_RATE, MIN_RATE, nextSeekLead, syncStep } from "./videoSync";

describe("Musikvideo nachregeln", () => {
  it("tut unter 0,08 s Abweichung nichts", () => {
    expect(syncStep(10.05, 10, 1)).toEqual({ kind: "hold" });
    expect(syncStep(9.93, 10, 1)).toEqual({ kind: "hold" });
  });

  it("gleicht bis 2 s über das Tempo an – Video voraus heißt langsamer", () => {
    expect(syncStep(10.1, 10, 1)).toEqual({ kind: "rate", rate: 0.95 });
    expect(syncStep(9.96, 10.0, 1.01)).toEqual({ kind: "rate", rate: 1.02 });
    expect(syncStep(8.5, 10, 1)).toEqual({ kind: "rate", rate: MAX_RATE });
    expect(syncStep(11.5, 10, 1)).toEqual({ kind: "rate", rate: MIN_RATE });
  });

  it("geht beim Angleichen erst unter 0,03 s zurück auf normales Tempo", () => {
    expect(syncStep(10.04, 10, 0.95)).toEqual({ kind: "rate", rate: 0.98 });
    expect(syncStep(10.02, 10, 0.97)).toEqual({ kind: "rate", rate: 1 });
  });

  it("schickt kein neues Tempo, wenn es schon stimmt", () => {
    expect(syncStep(10.1, 10, 0.95)).toEqual({ kind: "hold" });
  });

  it("springt ab 2 s Abweichung und hält dabei vor", () => {
    expect(syncStep(5, 10, 1)).toEqual({ kind: "seek", to: 10 });
    expect(syncStep(30, 10, 1, 0.4)).toEqual({ kind: "seek", to: 10.4 });
  });

  it("lernt den Vorhalt aus dem letzten Sprung", () => {
    expect(nextSeekLead(0, -0.4)).toBe(0.4); // Video kam 0,4 s zu spät
    expect(nextSeekLead(0.4, 0.1)).toBe(0.3); // diesmal 0,1 s zu früh
    expect(nextSeekLead(0.2, 0.5)).toBe(0); // nie negativ
    expect(nextSeekLead(1, -3)).toBe(1.5); // nie mehr als 1,5 s
  });
});

describe("Sync-Statistik", () => {
  it("meldet alle n Werte Mittel und Höchstwert und fängt dann neu an", () => {
    const reports: number[][] = [];
    const stats = createDriftStats(3, (average, max) => reports.push([average, max]));
    [10, 20, 30, 100].forEach((v) => stats.add(v));
    expect(reports).toEqual([[20, 30]]);
  });
});
