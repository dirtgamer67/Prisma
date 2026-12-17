import { describe, expect, it } from "vitest";
import { buildDockItems } from "./dockItems";

describe("buildDockItems", () => {
  const pinned = [
    { name: "Explorer", path: "C:\\Windows\\explorer.exe" },
    { name: "Firefox", path: "C:\\Program Files\\Mozilla Firefox\\firefox.exe" },
  ];

  it("markiert laufende angepinnte Apps und hängt andere laufende Apps an", () => {
    const result = buildDockItems(pinned, {
      activePath: "c:/program files/mozilla firefox/FIREFOX.EXE",
      apps: [
        { name: "Firefox", path: "C:\\Program Files\\Mozilla Firefox\\firefox.exe", windows: [1] },
        { name: "Code", path: "C:\\Code\\code.exe", windows: [2, 3] },
      ],
    });
    expect(result.pinned.map((i) => [i.name, i.running, i.active])).toEqual([
      ["Explorer", false, false],
      ["Firefox", true, true],
    ]);
    expect(result.others).toEqual([
      { name: "Code", path: "C:\\Code\\code.exe", pinned: false, running: true, active: false, windows: [2, 3] },
    ]);
  });

  it("ohne laufende Apps gibt es keine Extra-Einträge", () => {
    const result = buildDockItems(pinned, { apps: [], activePath: null });
    expect(result.others).toEqual([]);
    expect(result.pinned.every((i) => !i.running)).toBe(true);
  });
});
