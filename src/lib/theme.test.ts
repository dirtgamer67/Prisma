import { describe, expect, it } from "vitest";
import { DEFAULT_THEME, presetName, PRESETS, surfaceAlpha, themeVars } from "./theme";

describe("themeVars", () => {
  it("Standard-Theme ergibt die bisherige Optik", () => {
    expect(themeVars(DEFAULT_THEME)).toMatchObject({
      "--bar-radius": "8px",
      "--glass-edge": "rgba(255, 255, 255, 0.22)",
      "--glass-sheen": "linear-gradient(180deg, rgba(255, 255, 255, 0.12), rgba(255, 255, 255, 0.02))",
      "--glass-tint": "rgba(24, 24, 32, 0.69)",
    });
  });

  it("Ecken und Grenzen", () => {
    expect(themeVars({ ...DEFAULT_THEME, corners: "square" })["--bar-radius"]).toBe("0px");
    expect(themeVars({ ...DEFAULT_THEME, sheen: 5 })["--glass-edge"]).toBe("rgba(255, 255, 255, 0.44)");
    expect(themeVars({ ...DEFAULT_THEME, sheen: 1 })["--glass-sheen"]).toContain("0.45");
    expect(themeVars({ ...DEFAULT_THEME, sheen: 0 })["--glass-edge"]).toBe("rgba(255, 255, 255, 0)");
    expect(themeVars({ ...DEFAULT_THEME, strength: 1, tint: "#ff0000" })["--glass-tint"]).toBe("rgba(255, 0, 0, 0.95)");
    expect(themeVars({ ...DEFAULT_THEME, tint: "kaputt" })["--glass-tint"]).toBe("rgba(24, 24, 32, 0.69)");
  });
});

describe("Liquid Glass", () => {
  it("Panels: Normal deckt mehr als Klar, ohne Glas fast deckend", () => {
    const regular = surfaceAlpha(DEFAULT_THEME, true);
    const clear = surfaceAlpha({ ...DEFAULT_THEME, variant: "clear" }, true);
    expect(regular).toBe(0.69);
    expect(clear).toBe(0.455);
    expect(surfaceAlpha(DEFAULT_THEME, false)).toBe(0.94);
    expect(surfaceAlpha({ ...DEFAULT_THEME, reduceTransparency: true }, true)).toBe(0.97);
  });

  it("Tönung aus: Dock und Panels fast farblos, ohne Glas trotzdem lesbar", () => {
    const vars = themeVars({ ...DEFAULT_THEME, tinted: false });
    expect(vars["--glass-tint"]).toBe("rgba(24, 24, 32, 0.08)");
    expect(vars["--panel-bg"]).toBe(vars["--glass-tint"]);
    expect(surfaceAlpha({ ...DEFAULT_THEME, tinted: false }, false)).toBe(0.94);
    expect(surfaceAlpha({ ...DEFAULT_THEME, tinted: false, reduceTransparency: true }, true)).toBe(0.97);
  });

  it("Schalter, Unschärfe und Ecken wirken auf die Variablen", () => {
    const vars = themeVars(DEFAULT_THEME);
    expect(vars["--panel-radius"]).toBe("18px");
    expect(vars["--panel-bg"]).toBe("rgba(24, 24, 32, 0.69)");
    expect(vars["--scene-filter"]).toBe("blur(24px) saturate(1.6)");
    expect(themeVars({ ...DEFAULT_THEME, panels: false })["--panel-bg"]).toBe("rgba(24, 24, 32, 0.94)");
    expect(themeVars({ ...DEFAULT_THEME, blur: 0 })["--window-bg"]).toBe("rgba(24, 24, 32, 0.94)");
    expect(themeVars({ ...DEFAULT_THEME, scene: false })["--scene-filter"]).toBe("none");
    expect(themeVars({ ...DEFAULT_THEME, scene: false })["--scene-glass"]).toBe("0");
    expect(themeVars(DEFAULT_THEME)["--scene-glass"]).toBe("1");
    expect(themeVars({ ...DEFAULT_THEME, reduceTransparency: true })["--scene-filter"]).toBe("none");
    expect(themeVars({ ...DEFAULT_THEME, corners: "small" })["--panel-radius"]).toBe("10px");
  });
});

describe("presetName", () => {
  it("erkennt Vorlagen, auch bei Großbuchstaben in der Farbe", () => {
    expect(presetName({ ...PRESETS[2].theme, tint: PRESETS[2].theme.tint.toUpperCase() })).toBe("Nacht");
    expect(presetName({ ...DEFAULT_THEME, sheen: 0.51 })).toBeNull();
  });
});
