import { describe, expect, it } from "vitest";
import { dayKey, easterSunday, germanHolidays, isoWeek, monthGrid, nextHoliday } from "./calendar";

describe("Kalender", () => {
  it("Kalenderwochen nach ISO 8601 (auch am Jahreswechsel)", () => {
    expect(isoWeek(new Date(2026, 11, 19))).toBe(51);
    expect(isoWeek(new Date(2026, 0, 1))).toBe(1); // Donnerstag
    expect(isoWeek(new Date(2027, 0, 1))).toBe(53); // Freitag → KW 53 von 2026
    expect(isoWeek(new Date(2024, 11, 30))).toBe(1); // Montag → KW 1 von 2025
  });

  it("Monatsraster beginnt am Montag, endet am Sonntag", () => {
    const grid = monthGrid(2026, 11); // Dezember 2026, der 1. ist ein Dienstag
    expect(grid[0].days[0]).toEqual({ key: "2026-11-30", day: 30, inMonth: false, weekend: false });
    expect(grid[0].days[1].key).toBe("2026-12-01");
    expect(grid.at(-1)!.days.at(-1)!.key).toBe("2027-01-03");
    expect(grid.every((w) => w.days.length === 7)).toBe(true);
    expect(grid[0].week).toBe(49);
    expect(grid[0].days[5].weekend && grid[0].days[6].weekend).toBe(true);
  });

  it("Februar, der am Montag beginnt, hat genau 4 Zeilen", () => {
    expect(monthGrid(2027, 1)).toHaveLength(4); // 1.2.2027 = Montag, 28 Tage
  });

  it("Ostersonntag", () => {
    expect(dayKey(easterSunday(2026))).toBe("2026-04-05");
    expect(dayKey(easterSunday(2027))).toBe("2027-03-28");
    expect(dayKey(easterSunday(2025))).toBe("2025-04-20");
  });

  it("bundesweite Feiertage", () => {
    const h = germanHolidays(2026);
    expect(h.size).toBe(9);
    expect(h.get("2026-04-03")).toBe("Karfreitag");
    expect(h.get("2026-05-14")).toBe("Christi Himmelfahrt");
    expect(h.get("2026-05-25")).toBe("Pfingstmontag");
    expect(h.get("2026-10-03")).toBe("Tag der Deutschen Einheit");
  });

  it("nächster Feiertag, auch über den Jahreswechsel", () => {
    expect(nextHoliday(new Date(2026, 11, 19))).toEqual({ name: "1. Weihnachtstag", key: "2026-12-25", inDays: 6 });
    expect(nextHoliday(new Date(2026, 11, 27))).toEqual({ name: "Neujahr", key: "2027-01-01", inDays: 5 });
    expect(nextHoliday(new Date(2026, 11, 25))?.inDays).toBe(0);
  });
});
