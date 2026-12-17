// Rechtsklick-Menü als echtes Windows-Menü.

import { Menu } from "@tauri-apps/api/menu";
import { reportError } from "./api";
import type { DockItem } from "./types";

export interface MenuActions {
  togglePin: () => void;
  quit: () => void;
}

/**
 * Das zuletzt gezeigte Menü. Es wird erst aufgeräumt, wenn das nächste aufgeht –
 * und zwar BEVOR es aufgeht. Früher lief dafür ein 1-s-Timer: Ging innerhalb dieser
 * Sekunde schon das nächste Menü auf, wurde das alte während des offenen Menüs
 * geschlossen, und der Haupt-Thread wartete auf sich selbst (Dock hing für immer).
 */
let previousMenu: Menu | null = null;

export async function showItemMenu(item: DockItem, actions: MenuActions): Promise<void> {
  if (previousMenu) {
    const old = previousMenu;
    previousMenu = null;
    await old.close().catch((err) => reportError("Menü schließen", err));
  }
  const items = [
    { id: "pin", text: item.pinned ? "Vom Dock lösen" : "Im Dock anheften", action: actions.togglePin },
  ];
  if (item.running) {
    items.push({ id: "quit", text: "Beenden", action: actions.quit });
  }
  const menu = await Menu.new({ items });
  // Erst beim nächsten Menü freigeben: so kommt die Klick-Aktion sicher noch an.
  previousMenu = menu;
  await menu.popup();
}
