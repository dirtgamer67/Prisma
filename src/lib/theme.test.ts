import { describe, expect, it } from "vitest";
import { DEFAULT_THEME, presetName, PRESETS, themeVars } from "./theme";

describe("themeVars", () => {
  it("Standard-Theme ergibt die bisherige Optik", () => {
    expect(themeVars(DEFAULT_THEME)).toEqual({
      "--bar-radius": "8px",
      "--glass-edge": "rgba(255, 255, 255, 0.22)",
      "--glass-sheen": "linear-gradient(180deg, rgba(255, 255, 255, 0.12), rgba(255, 255, 255, 0.02))",
    });
  });

  it("Ecken und Grenzen", () => {
    expect(themeVars({ ...DEFAULT_THEME, corners: "square" })["--bar-radius"]).toBe("0px");
    expect(themeVars({ ...DEFAULT_THEME, sheen: 5 })["--glass-edge"]).toBe("rgba(255, 255, 255, 0.36)");
  });
});

describe("presetName", () => {
  it("erkennt Vorlagen, auch bei Großbuchstaben in der Farbe", () => {
    expect(presetName({ ...PRESETS[2].theme, tint: PRESETS[2].theme.tint.toUpperCase() })).toBe("Nacht");
    expect(presetName({ ...DEFAULT_THEME, sheen: 0.51 })).toBeNull();
  });
});
