import { describe, expect, it } from "vitest";
import { menuEntries, type MenuActions } from "./dockMenu";
import type { DockItem } from "./types";

const noop = () => {};
const actions: MenuActions = { open: noop, launchNew: noop, togglePin: noop, showInFolder: noop, quit: noop };
const item = (over: Partial<DockItem>) => ({ name: "Firefox", path: "C:\\ff.exe", pinned: true, running: false, windows: [], ...over }) as DockItem;

describe("menuEntries", () => {
  it("nicht laufend: Öffnen, Lösen, Speicherort – kein Beenden", () => {
    expect(menuEntries(item({}), actions).map((e) => e.label)).toEqual(["Öffnen", "Vom Dock lösen", "Dateispeicherort öffnen"]);
  });

  it("laufend mit mehreren Fenstern: Neues Fenster, Anheften, alle schließen (rot)", () => {
    const entries = menuEntries(item({ pinned: false, running: true, windows: [{}, {}] as DockItem["windows"] }), actions);
    expect(entries.map((e) => e.label)).toEqual(["Neues Fenster", "Im Dock anheften", "Dateispeicherort öffnen", "Alle 2 Fenster schließen"]);
    expect(entries.at(-1)?.danger).toBe(true);
  });

  it("laufend mit einem Fenster: Beenden", () => {
    const entries = menuEntries(item({ running: true, windows: [{}] as DockItem["windows"] }), actions);
    expect(entries.at(-1)?.label).toBe("Beenden");
  });
});
