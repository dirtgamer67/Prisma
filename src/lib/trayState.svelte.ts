// Gemeinsamer Stand der Tray-Icons für die Leiste im Dock und das Überlauf-Panel.
import * as api from "./api";
import type { TrayItem } from "./types";

export type TrayButton = "left" | "right" | "double";

export interface TrayState {
  readonly items: TrayItem[];
  click(item: TrayItem, button: TrayButton): void;
}

/** Lädt die Icons und hört auf Änderungen. Gibt den Stand und eine Aufräum-Funktion zurück. */
export function createTrayState(): TrayState & { destroy(): void } {
  let items = $state<TrayItem[]>([]);
  api.trayIcons().then((list) => (items = list)).catch((err) => api.reportError("Tray-Icons laden", err));
  const off = api.onTrayChanged((list) => (items = list));
  return {
    get items() {
      return items;
    },
    click(item, button) {
      api.trayClick(item.id, button).catch((err) => api.reportError("Tray-Klick", err));
    },
    destroy() {
      off.then((unlisten) => unlisten()).catch((err) => api.reportError("Tray abmelden", err));
    },
  };
}
