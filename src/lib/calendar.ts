// Kalender fürs Kontrollzentrum: Monatsraster (Montag zuerst, mit Kalenderwochen nach ISO 8601)
// und die bundesweiten Feiertage in Deutschland (Ostern nach der Gaußschen Osterformel).
// Reine Logik, getestet in calendar.test.ts.

export interface CalendarDay {
  /** "2026-12-24" */
  key: string;
  day: number;
  inMonth: boolean;
  weekend: boolean;
}

export interface CalendarWeek {
  /** Kalenderwoche (ISO 8601). */
  week: number;
  days: CalendarDay[];
}

const pad = (n: number) => String(n).padStart(2, "0");

export function dayKey(date: Date): string {
  return `${date.getFullYear()}-${pad(date.getMonth() + 1)}-${pad(date.getDate())}`;
}

/** Kalenderwoche nach ISO 8601: Die Woche mit dem ersten Donnerstag des Jahres ist KW 1. */
export function isoWeek(date: Date): number {
  const d = new Date(Date.UTC(date.getFullYear(), date.getMonth(), date.getDate()));
  const weekday = d.getUTCDay() || 7; // Montag = 1 … Sonntag = 7
  d.setUTCDate(d.getUTCDate() + 4 - weekday); // Donnerstag dieser Woche
  const yearStart = Date.UTC(d.getUTCFullYear(), 0, 1);
  return Math.ceil(((d.getTime() - yearStart) / 86_400_000 + 1) / 7);
}

/** Alle Wochen, die den Monat berühren (4–6 Zeilen). `month`: 0 = Januar. */
export function monthGrid(year: number, month: number): CalendarWeek[] {
  const first = new Date(year, month, 1);
  const offset = (first.getDay() + 6) % 7; // Tage vor dem 1. bis zum Montag
  const start = new Date(year, month, 1 - offset);
  const weeks: CalendarWeek[] = [];
  for (let cursor = new Date(start); ; ) {
    const days: CalendarDay[] = [];
    const week = isoWeek(cursor);
    for (let i = 0; i < 7; i++) {
      days.push({ key: dayKey(cursor), day: cursor.getDate(), inMonth: cursor.getMonth() === month, weekend: i >= 5 });
      cursor = new Date(cursor.getFullYear(), cursor.getMonth(), cursor.getDate() + 1);
    }
    weeks.push({ week, days });
    if (cursor.getMonth() !== month) break;
  }
  return weeks;
}

/** Ostersonntag (gregorianisch, anonyme Gaußsche Formel). */
export function easterSunday(year: number): Date {
  const a = year % 19;
  const b = Math.floor(year / 100);
  const c = year % 100;
  const d = Math.floor(b / 4);
  const e = b % 4;
  const f = Math.floor((b + 8) / 25);
  const g = Math.floor((b - f + 1) / 3);
  const h = (19 * a + b - d - g + 15) % 30;
  const i = Math.floor(c / 4);
  const k = c % 4;
  const l = (32 + 2 * e + 2 * i - h - k) % 7;
  const m = Math.floor((a + 11 * h + 22 * l) / 451);
  const month = Math.floor((h + l - 7 * m + 114) / 31);
  const day = ((h + l - 7 * m + 114) % 31) + 1;
  return new Date(year, month - 1, day);
}

/** Bundesweite gesetzliche Feiertage: Datum-Schlüssel → Name. */
export function germanHolidays(year: number): Map<string, string> {
  const easter = easterSunday(year);
  const fromEaster = (days: number) => dayKey(new Date(year, easter.getMonth(), easter.getDate() + days));
  return new Map([
    [`${year}-01-01`, "Neujahr"],
    [fromEaster(-2), "Karfreitag"],
    [fromEaster(1), "Ostermontag"],
    [`${year}-05-01`, "Tag der Arbeit"],
    [fromEaster(39), "Christi Himmelfahrt"],
    [fromEaster(50), "Pfingstmontag"],
    [`${year}-10-03`, "Tag der Deutschen Einheit"],
    [`${year}-12-25`, "1. Weihnachtstag"],
    [`${year}-12-26`, "2. Weihnachtstag"],
  ]);
}

/** Nächster Feiertag ab heute (für die Kachel): Name und in wie vielen Tagen. */
export function nextHoliday(today: Date): { name: string; key: string; inDays: number } | null {
  const start = new Date(today.getFullYear(), today.getMonth(), today.getDate());
  for (const year of [start.getFullYear(), start.getFullYear() + 1]) {
    const upcoming = [...germanHolidays(year)].filter(([key]) => key >= dayKey(start)).sort(([a], [b]) => a.localeCompare(b));
    if (upcoming.length) {
      const [key, name] = upcoming[0];
      const [y, m, d] = key.split("-").map(Number);
      const inDays = Math.round((new Date(y, m - 1, d).getTime() - start.getTime()) / 86_400_000);
      return { name, key, inDays };
    }
  }
  return null;
}
