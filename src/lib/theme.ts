// Themes: Optik des Docks. Rust speichert und prüft (theme.rs) und setzt das Acrylic-Glas;
// hier wird daraus CSS (gilt in allen Fenstern, siehe routes/+layout.svelte).

export type Corners = "round" | "small" | "square";

export interface Theme {
  /** Tönung des Glases, „#rrggbb“. */
  tint: string;
  /** Deckkraft der Tönung 0..1 (1 = Balken ganz in der Farbe). */
  strength: number;
  /** Unschärfe des Glases 0..1 (0 = aus, scharfer Hintergrund). */
  blur: number;
  /** Glanz und Randhelligkeit 0..1. */
  sheen: number;
  corners: Corners;
  /** Liquid-Glass-Effekte (Lichtfleck, Glas-Dicke, Federn beim Klick) – gilt über die Klasse `liquid` an <html>. */
  light: boolean;
}

export const DEFAULT_THEME: Theme = { tint: "#181820", strength: 0.35, blur: 1, sheen: 0.5, corners: "round", light: true };

/** Fertige Vorlagen für die Einstellungen. */
export const PRESETS: { name: string; theme: Theme }[] = [
  { name: "Prisma", theme: DEFAULT_THEME },
  { name: "Klar", theme: { tint: "#202030", strength: 0.05, blur: 0, sheen: 0.7, corners: "round", light: true } },
  { name: "Nacht", theme: { tint: "#07070b", strength: 0.8, blur: 1, sheen: 0.3, corners: "round", light: true } },
  { name: "Ozean", theme: { tint: "#0b2a4a", strength: 0.45, blur: 1, sheen: 0.55, corners: "round", light: true } },
  { name: "Sakura", theme: { tint: "#4a1c33", strength: 0.42, blur: 0.7, sheen: 0.6, corners: "round", light: true } },
  { name: "Wald", theme: { tint: "#123a24", strength: 0.42, blur: 1, sheen: 0.45, corners: "small", light: true } },
  { name: "Kante", theme: { tint: "#141414", strength: 1, blur: 0, sheen: 0.25, corners: "square", light: true } },
];

const RADIUS: Record<Corners, number> = { round: 8, small: 4, square: 0 };

const round3 = (value: number) => Math.round(Math.min(1, Math.max(0, value)) * 1000) / 1000;

/** „#rrggbb“ → „r, g, b“ (kaputte Farbe → Standard). */
function rgbOf(hex: string): string {
  const match = /^#([0-9a-f]{2})([0-9a-f]{2})([0-9a-f]{2})$/i.exec(hex) ?? /^#(..)(..)(..)$/.exec(DEFAULT_THEME.tint)!;
  return match.slice(1, 4).map((part) => parseInt(part, 16)).join(", ");
}

/** Glanz oben: bis 0,5 wie bisher (0..0,12), darüber deutlich kräftiger (bis 0,45). */
const sheenTop = (sheen: number) => (sheen <= 0.5 ? sheen * 0.24 : 0.12 + (sheen - 0.5) * 0.66);

/**
 * CSS-Variablen für ein Theme (bei DEFAULT_THEME = die Standardwerte aus glass.css).
 * Glanz 0..1 reicht bis zu kräftigem Glanz (0,5 = bisherige Optik); Tönung bis ganz deckend.
 */
export function themeVars(theme: Theme): Record<string, string> {
  const sheen = Math.min(1, Math.max(0, theme.sheen));
  return {
    "--bar-radius": `${RADIUS[theme.corners] ?? RADIUS.round}px`,
    "--glass-edge": `rgba(255, 255, 255, ${round3(sheen * 0.44)})`,
    "--glass-sheen": `linear-gradient(180deg, rgba(255, 255, 255, ${round3(sheenTop(sheen))}), rgba(255, 255, 255, ${round3(sheen * 0.04)}))`,
    "--glass-tint": `rgba(${rgbOf(theme.tint)}, ${round3(theme.strength)})`,
  };
}

/** Ist das Theme genau eine Vorlage? (für die Markierung in den Einstellungen; Lichteffekte zählen nicht) */
export function presetName(theme: Theme): string | null {
  const same = (a: Theme, b: Theme) =>
    a.tint.toLowerCase() === b.tint.toLowerCase() &&
    Math.abs(a.strength - b.strength) < 0.005 &&
    Math.abs(a.blur - b.blur) < 0.005 &&
    Math.abs(a.sheen - b.sheen) < 0.005 &&
    a.corners === b.corners;
  return PRESETS.find((preset) => same(preset.theme, theme))?.name ?? null;
}
