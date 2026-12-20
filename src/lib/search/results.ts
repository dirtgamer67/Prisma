// Ergebnisliste der Schnellsuche zusammenstellen: Rechnung/Umrechnung, Apps, Dateien, Websuche.
import { calculate, formatNumber } from "./calc";
import { best } from "./rank";
import { convert } from "./units";
import type { SearchEntry } from "../types";

export type SearchResult =
  | { kind: "answer"; title: string; subtitle: string; copy: string }
  | { kind: "app" | "file"; title: string; subtitle: string; path: string }
  | { kind: "web"; title: string; subtitle: string; query: string }
  | { kind: "jarvis"; title: string; subtitle: string; text: string };

/** „Jarvis, …“ / „jarvis …“ am Anfang: die Frage ohne Anrede (sonst null). */
export function jarvisQuestion(query: string): string | null {
  const match = /^jarvis[\s,:]+(.+)$/i.exec(query.trim());
  return match ? match[1].trim() : null;
}

export const MAX_APPS = 6;
export const MAX_FILES = 5;

/** Spiele aus Steam/Epic (Startmenü-Liste von Windows oder ihre Verknüpfungen). */
export function isGame(path: string): boolean {
  return /steam:\/\/rungameid\/|com\.epicgames\.launcher:\/\/apps\//i.test(path);
}

export function buildResults(query: string, entries: SearchEntry[], jarvis = false): SearchResult[] {
  const q = query.trim();
  if (!q) return [];
  const results: SearchResult[] = [];
  // Jarvis (Sprachassistent) fragen: mit „Jarvis, …“ ganz oben, sonst vor der Websuche.
  const addressed = jarvis ? jarvisQuestion(q) : null;
  const ask = (text: string): SearchResult => ({ kind: "jarvis", title: `„${text}“ an Jarvis schicken`, subtitle: "Jarvis antwortet im Dock", text });
  if (addressed) results.push(ask(addressed));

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
  if (jarvis && !addressed) results.push(ask(q));
  results.push({ kind: "web", title: `„${q}“ im Web suchen`, subtitle: "Google im Standard-Browser", query: q });
  return results;
}
