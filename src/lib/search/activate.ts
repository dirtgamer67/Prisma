// Ein Suchergebnis ausführen – gemeinsam für Schnellsuche und Startmenü.
import * as api from "../api";
import type { SearchResult } from "./results";

/** App/Datei öffnen, im Web suchen oder (Rechnung) das Ergebnis kopieren. Rust schließt die Fenster. */
export async function activate(result: SearchResult | undefined): Promise<void> {
  if (!result) return;
  try {
    if (result.kind === "answer") {
      await navigator.clipboard.writeText(result.copy);
      await api.hidePopups();
    } else if (result.kind === "jarvis") {
      await api.hidePopups();
      await api.jarvisAction("senden", null, result.text);
    } else if (result.kind === "web") {
      await api.searchWeb(result.query);
    } else {
      await api.openSearchResult(result.path);
    }
  } catch (err) {
    api.reportError("Suchergebnis öffnen", err);
  }
}

/** ↑/↓ im Ergebnis-Index, rundherum. */
export function step(selected: number, count: number, direction: 1 | -1): number {
  return count === 0 ? 0 : (selected + direction + count) % count;
}
