// Themes: Optik des Docks. Rust speichert und prüft (theme.rs) und setzt das Acrylic-Glas;
// hier wird daraus CSS (gilt in allen Fenstern, siehe routes/+layout.svelte).

export type Corners = "round" | "small" | "square";
/** Apples zwei Glas-Varianten: „regular“ deckt mehr (Text gut lesbar), „clear“ lässt mehr durch. */
export type GlassVariant = "regular" | "clear";

export interface Theme {
  /** Tönung des Glases, „#rrggbb“. */
  tint: string;
  /** Tönung an? Aus = Glasflächen fast farblos (nur mit echtem Glas dahinter, sonst wäre Text unlesbar). */
  tinted: boolean;
  /** Deckkraft der Tönung 0..1 (1 = Balken ganz in der Farbe). */
  strength: number;
  /** Unschärfe des Glases 0..1 (0 = aus, scharfer Hintergrund). */
  blur: number;
  /** Glanz und Randhelligkeit 0..1. */
  sheen: number;
  corners: Corners;
  /** Liquid-Glass-Effekte (Lichtfleck, Glas-Dicke, Federn beim Klick) – gilt über die Klasse `liquid` an <html>. */
  light: boolean;
  /** Echtes Glas hinter den Panels über dem Dock (panel_glass.rs). */
  panels: boolean;
  /** Glas für Suche, Startmenü, Einstellungen (window_glass.rs). */
  windows: boolean;
  /** Glas-Karten im Musik-Modus (CSS-Unschärfe über dem Video). */
  scene: boolean;
  variant: GlassVariant;
  /** Barrierefreiheit: alle Flächen fast deckend, keine Unschärfe. */
  reduceTransparency: boolean;
  /** Panels, Startmenü und Suche gehen als Glas-Blase auf (bubble.ts); aus = nur Einblenden. */
  bubbles: boolean;
}

/** Aussehen einer Vorlage (ohne Schalter – die behält der Nutzer beim Wechseln). */
export type Look = Pick<Theme, "tint" | "strength" | "blur" | "sheen" | "corners">;

export const DEFAULT_THEME: Theme = {
  tint: "#181820",
  tinted: true,
  strength: 0.35,
  blur: 1,
  sheen: 0.5,
  corners: "round",
  light: true,
  panels: true,
  windows: true,
  scene: true,
  variant: "regular",
  reduceTransparency: false,
  bubbles: true,
};

/** Fertige Vorlagen für die Einstellungen. */
export const PRESETS: { name: string; theme: Look }[] = [
  { name: "Prisma", theme: { tint: "#181820", strength: 0.35, blur: 1, sheen: 0.5, corners: "round" } },
  { name: "Klar", theme: { tint: "#202030", strength: 0.05, blur: 0, sheen: 0.7, corners: "round" } },
  { name: "Nacht", theme: { tint: "#07070b", strength: 0.8, blur: 1, sheen: 0.3, corners: "round" } },
  { name: "Ozean", theme: { tint: "#0b2a4a", strength: 0.45, blur: 1, sheen: 0.55, corners: "round" } },
  { name: "Sakura", theme: { tint: "#4a1c33", strength: 0.42, blur: 0.7, sheen: 0.6, corners: "round" } },
  { name: "Wald", theme: { tint: "#123a24", strength: 0.42, blur: 1, sheen: 0.45, corners: "small" } },
  { name: "Kante", theme: { tint: "#141414", strength: 1, blur: 0, sheen: 0.25, corners: "square" } },
];

const RADIUS: Record<Corners, number> = { round: 8, small: 4, square: 0 };
/** Ecken der schwebenden Panels – gleich wie `Corners::panel_radius` in theme.rs (Glas-Form). */
const PANEL_RADIUS: Record<Corners, number> = { round: 18, small: 10, square: 0 };

/** Tönung aus: nur ein Hauch Farbe, damit Text über hellem Hintergrund nicht ganz verschwindet. */
export const UNTINTED_ALPHA = 0.08;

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
  const rgb = rgbOf(theme.tint);
  const blurOn = theme.blur > 0.004; // wie `blur_alpha` in theme.rs
  const scene = theme.scene && !theme.reduceTransparency;
  // Dock und Panels in genau derselben Farbe – sonst passt die Blasen-Animation (Panel wächst
  // aus dem Balken) nicht zusammen. „Farbe deckt“ und „Normal/Klar“ stellen beides gemeinsam ein.
  const panelBg = `rgba(${rgb}, ${surfaceAlpha(theme, theme.panels && blurOn)})`;
  return {
    "--bar-radius": `${RADIUS[theme.corners] ?? RADIUS.round}px`,
    "--panel-radius": `${PANEL_RADIUS[theme.corners] ?? PANEL_RADIUS.round}px`,
    "--panel-bg": panelBg,
    "--window-bg": `rgba(${rgb}, ${surfaceAlpha(theme, theme.windows && blurOn)})`,
    // Musik-Modus: immer „Klar“ (Glas über Video, Apples Regel), Unschärfe per CSS in der Seite.
    "--scene-bg": `rgba(${rgb}, ${scene ? round3(0.2 + theme.strength * 0.4) : 0.55})`,
    "--scene-filter": scene && blurOn ? `blur(${Math.round(6 + theme.blur * 18)}px) saturate(1.6)` : "none",
    // Glas-Uhr im Musik-Modus an (1) oder klassische Ziffern (0) – SceneClock.svelte.
    "--scene-glass": scene ? "1" : "0",
    "--glass-edge": `rgba(255, 255, 255, ${round3(sheen * 0.44)})`,
    "--glass-sheen": `linear-gradient(180deg, rgba(255, 255, 255, ${round3(sheenTop(sheen))}), rgba(255, 255, 255, ${round3(sheen * 0.04)}))`,
    "--glass-tint": panelBg,
  };
}

/**
 * Deckkraft einer Glasfläche mit Text. Echtes Glas dahinter: „Normal“ 0,55–0,95, „Klar“ 0,28–0,78
 * (je nach „Farbe deckt“). Ohne Glas fast deckend, damit Text auf jedem Hintergrund lesbar bleibt.
 */
export function surfaceAlpha(theme: Theme, glass: boolean): number {
  if (theme.reduceTransparency) return 0.97;
  if (!glass) return 0.94;
  if (!theme.tinted) return UNTINTED_ALPHA;
  const strength = Math.min(1, Math.max(0, theme.strength));
  return round3(theme.variant === "clear" ? 0.28 + strength * 0.5 : 0.55 + strength * 0.4);
}

/** Ist das Theme genau eine Vorlage? (für die Markierung in den Einstellungen; Lichteffekte zählen nicht) */
export function presetName(theme: Look): string | null {
  const same = (a: Look, b: Look) =>
    a.tint.toLowerCase() === b.tint.toLowerCase() &&
    Math.abs(a.strength - b.strength) < 0.005 &&
    Math.abs(a.blur - b.blur) < 0.005 &&
    Math.abs(a.sheen - b.sheen) < 0.005 &&
    a.corners === b.corners;
  return PRESETS.find((preset) => same(preset.theme, theme))?.name ?? null;
}
