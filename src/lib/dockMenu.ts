// Einträge des Glas-Kontextmenüs für ein Dock-Icon (reine Logik, getestet).
import type { DockItem } from "./types";

export interface MenuActions {
  open: () => void;
  launchNew: () => void;
  togglePin: () => void;
  showInFolder: () => void;
  quit: () => void;
}

export interface MenuEntry {
  label: string;
  run: () => void;
  danger?: boolean;
}

/** Läuft die App, gibt es „Neues Fenster“ und „Beenden“, sonst „Öffnen“. */
export function menuEntries(item: DockItem, actions: MenuActions): MenuEntry[] {
  const entries: MenuEntry[] = [
    item.running ? { label: "Neues Fenster", run: actions.launchNew } : { label: "Öffnen", run: actions.open },
    { label: item.pinned ? "Vom Dock lösen" : "Im Dock anheften", run: actions.togglePin },
    { label: "Dateispeicherort öffnen", run: actions.showInFolder },
  ];
  if (item.running) {
    const count = item.windows.length;
    entries.push({ label: count > 1 ? `Alle ${count} Fenster schließen` : "Beenden", run: actions.quit, danger: true });
  }
  return entries;
}
