// Themes: Optik des Docks. Rust speichert und prüft (theme.rs) und setzt das Acrylic-Glas;
// hier wird daraus CSS (gilt in allen Fenstern, siehe routes/+layout.svelte).

export type Corners = "round" | "small" | "square";

export interface Theme {
  /** Tönung des Glases, „#rrggbb“. */
  tint: string;
  /** Deckkraft der Tönung 0..1. */
  strength: number;
  /** Glanz und Randhelligkeit 0..1. */
  sheen: number;
  corners: Corners;
}

export const DEFAULT_THEME: Theme = { tint: "#181820", strength: 0.35, sheen: 0.5, corners: "round" };

/** Fertige Vorlagen für die Einstellungen. */
export const PRESETS: { name: string; theme: Theme }[] = [
  { name: "Prisma", theme: DEFAULT_THEME },
  { name: "Klar", theme: { tint: "#202030", strength: 0.08, sheen: 0.75, corners: "round" } },
  { name: "Nacht", theme: { tint: "#07070b", strength: 0.78, sheen: 0.3, corners: "round" } },
  { name: "Ozean", theme: { tint: "#0b2a4a", strength: 0.45, sheen: 0.55, corners: "round" } },
  { name: "Sakura", theme: { tint: "#4a1c33", strength: 0.42, sheen: 0.6, corners: "round" } },
  { name: "Wald", theme: { tint: "#123a24", strength: 0.42, sheen: 0.45, corners: "small" } },
  { name: "Kante", theme: { tint: "#141414", strength: 0.55, sheen: 0.35, corners: "square" } },
];

const RADIUS: Record<Corners, number> = { round: 8, small: 4, square: 0 };

const round3 = (value: number) => Math.round(Math.min(1, Math.max(0, value)) * 1000) / 1000;

/** CSS-Variablen für ein Theme (die Werte, die glass.css als Standard hat, ergeben sich bei DEFAULT_THEME). */
export function themeVars(theme: Theme): Record<string, string> {
  const sheen = Math.min(1, Math.max(0, theme.sheen));
  return {
    "--bar-radius": `${RADIUS[theme.corners] ?? RADIUS.round}px`,
    "--glass-edge": `rgba(255, 255, 255, ${round3(0.08 + sheen * 0.28)})`,
    "--glass-sheen": `linear-gradient(180deg, rgba(255, 255, 255, ${round3(sheen * 0.24)}), rgba(255, 255, 255, ${round3(sheen * 0.04)}))`,
  };
}

/** Ist das Theme genau eine Vorlage? (für die Markierung in den Einstellungen) */
export function presetName(theme: Theme): string | null {
  const same = (a: Theme, b: Theme) =>
    a.tint.toLowerCase() === b.tint.toLowerCase() &&
    Math.abs(a.strength - b.strength) < 0.005 &&
    Math.abs(a.sheen - b.sheen) < 0.005 &&
    a.corners === b.corners;
  return PRESETS.find((preset) => same(preset.theme, theme))?.name ?? null;
}
