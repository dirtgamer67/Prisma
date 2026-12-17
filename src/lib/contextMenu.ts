// Rechtsklick-Menü als echtes Windows-Menü.

import { Menu } from "@tauri-apps/api/menu";
import { reportError } from "./api";
import type { DockItem } from "./types";

export interface MenuActions {
  togglePin: () => void;
  quit: () => void;
}

export async function showItemMenu(item: DockItem, actions: MenuActions): Promise<void> {
  const items = [
    { id: "pin", text: item.pinned ? "Vom Dock lösen" : "Im Dock anheften", action: actions.togglePin },
  ];
  if (item.running) {
    items.push({ id: "quit", text: "Beenden", action: actions.quit });
  }
  const menu = await Menu.new({ items });
  await menu.popup();
  // Menü-Ressource später freigeben (erst nachdem die Klick-Aktion angekommen ist).
  setTimeout(() => menu.close().catch((err) => reportError("Menü schließen", err)), 1000);
}
