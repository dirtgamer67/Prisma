// Ergebnisliste der Schnellsuche zusammenstellen: Rechnung/Umrechnung, Apps, Dateien, Websuche.
import { calculate, formatNumber } from "./calc";
import { best } from "./rank";
import { convert } from "./units";
import type { SearchEntry } from "../types";

export type SearchResult =
  | { kind: "answer"; title: string; subtitle: string; copy: string }
  | { kind: "app" | "file"; title: string; subtitle: string; path: string }
  | { kind: "web"; title: string; subtitle: string; query: string };

export const MAX_APPS = 6;
export const MAX_FILES = 5;

/** Spiele aus Steam/Epic (Startmenü-Liste von Windows oder ihre Verknüpfungen). */
export function isGame(path: string): boolean {
  return /steam:\/\/rungameid\/|com\.epicgames\.launcher:\/\/apps\//i.test(path);
}

export function buildResults(query: string, entries: SearchEntry[]): SearchResult[] {
  const q = query.trim();
  if (!q) return [];
  const results: SearchResult[] = [];

  const conversion = convert(q);
  const number = conversion ? null : calculate(q);
  if (conversion) {
    const text = `${formatNumber(conversion.value)} ${conversion.unit}`;
    results.push({ kind: "answer", title: text, subtitle: "Umrechnung · Enter kopiert", copy: text });
  } else if (number !== null) {
    const text = formatNumber(number);
    results.push({ kind: "answer", title: text, subtitle: "Rechner · Enter kopiert", copy: text });
  }

  const apps = entries.filter((e) => e.kind === "app");
  const files = entries.filter((e) => e.kind === "file");
  for (const app of best(apps, q, (e) => e.name, MAX_APPS)) {
    results.push({ kind: "app", title: app.name, subtitle: isGame(app.path) ? "Spiel" : "App", path: app.path });
  }
  for (const file of best(files, q, (e) => e.name, MAX_FILES)) {
    results.push({ kind: "file", title: file.name, subtitle: file.folder ?? "Datei", path: file.path });
  }
  results.push({ kind: "web", title: `„${q}“ im Web suchen`, subtitle: "Google im Standard-Browser", query: q });
  return results;
}
