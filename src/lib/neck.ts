// Flüssiger „Hals“ zwischen Dock-Balken und Panel (wie zwei Glas-Tropfen, die sich trennen):
// Beim Öffnen hängt das Panel zuerst mit einer breiten Brücke am Balken, die Brücke wird zur
// Taille, reißt, und die beiden Reste ziehen sich als kleine Nasen zurück. Beim Schließen
// läuft das rückwärts. Reine Geometrie (getestet) – gezeichnet wird in PanelNeck.svelte.

export interface NeckGeometry {
  /** Mitte des Halses (x). */
  cx: number;
  /** Unterkante des Panels (y, oben). */
  top: number;
  /** Oberkante des Balkens (y, unten). */
  bottom: number;
  /** Breite des Panels – der Hals wird höchstens etwa halb so breit. */
  width: number;
}

export interface NeckPaths {
  /** Gefüllte Fläche ("" = nichts zu zeichnen). */
  fill: string;
  /** Nur die gebogenen Seitenkanten (für die Lichtkante). */
  edges: string;
}

/** Bis hier wird die Taille schmaler; danach ist sie gerissen und die Nasen schrumpfen. */
export const BREAK_AT = 0.8;

const r = (v: number) => Math.round(v * 10) / 10;

/**
 * Pfade für den Hals. `p` = wie weit die Trennung ist: 0 = ganz verbunden, 1 = getrennt und weg.
 */
export function neckPaths(g: NeckGeometry, p: number): NeckPaths {
  if (p >= 1 || g.width <= 0) return { fill: "", edges: "" };
  const h = Math.max(4, g.bottom - g.top);
  // Enden bleiben innerhalb der Form (sonst stehen sie als spitze „Flügel“ seitlich über),
  // am Balken etwas breiter wie ein Fuß.
  const topEnd = Math.min(Math.max(g.width * 0.4, 6), g.width / 2 - 1, 110);
  const botEnd = topEnd * 1.3 + 4;
  const { cx, top: y1, bottom: y0 } = g;
  const x = (d: number) => r(cx + d);

  if (p < BREAK_AT) {
    const q = p / BREAK_AT;
    const a = topEnd * 0.7 * (1 - q * q * (3 - 2 * q)) ** 0.6; // Taille wird weich schmaler
    const ym = (y1 + y0) / 2;
    // eine Seite von oben nach unten (s = -1 links, +1 rechts); weiche, runde Kehlen
    const side = (sgn: number) =>
      `C ${x(sgn * (a + (topEnd - a) * 0.45))} ${r(y1)} ${x(sgn * a)} ${r(ym - h * 0.32)} ${x(sgn * a)} ${r(ym)}` +
      ` C ${x(sgn * a)} ${r(ym + h * 0.32)} ${x(sgn * (a + (botEnd - a) * 0.45))} ${r(y0)} ${x(sgn * botEnd)} ${r(y0)}`;
    const sideUp = (sgn: number) =>
      `C ${x(sgn * (a + (botEnd - a) * 0.45))} ${r(y0)} ${x(sgn * a)} ${r(ym + h * 0.32)} ${x(sgn * a)} ${r(ym)}` +
      ` C ${x(sgn * a)} ${r(ym - h * 0.32)} ${x(sgn * (a + (topEnd - a) * 0.45))} ${r(y1)} ${x(sgn * topEnd)} ${r(y1)}`;
    const fill = `M ${x(-topEnd)} ${r(y1)} ${side(-1)} L ${x(botEnd)} ${r(y0)} ${sideUp(1)} Z`;
    const edges = `M ${x(-topEnd)} ${r(y1)} ${side(-1)} M ${x(topEnd)} ${r(y1)} ${side(1)}`;
    return { fill, edges };
  }

  // Gerissen: zwei runde Nasen (am Panel nach unten, am Balken nach oben) ziehen sich zurück.
  const s = (p - BREAK_AT) / (1 - BREAK_AT);
  const shrink = (1 - s) ** 1.5;
  const len = (h / 2) * shrink;
  if (len < 0.5) return { fill: "", edges: "" };
  const nub = (y: number, dir: number, half: number) => {
    const w = half * (0.45 + 0.55 * (1 - s));
    const tip = r(y + dir * len);
    const d = `M ${x(-w)} ${r(y)} C ${x(-w * 0.55)} ${r(y)} ${x(-w * 0.45)} ${tip} ${x(0)} ${tip} C ${x(w * 0.45)} ${tip} ${x(w * 0.55)} ${r(y)} ${x(w)} ${r(y)}`;
    return { fill: `${d} Z`, edges: d };
  };
  const upper = nub(y1, 1, topEnd * 0.8);
  const lower = nub(y0, -1, botEnd * 0.8);
  return { fill: `${upper.fill} ${lower.fill}`, edges: `${upper.edges} ${lower.edges}` };
}

/** Öffnen: Trennung aus dem Fortschritt (0..1, wie morph.ts): Der Hals hält die Form lange am
 *  Balken, wird beim Aufgehen zur Taille, reißt und ist bei 62 % weg – alles ohne Ruck. */
export function detachIn(t: number): number {
  return smooth(t / 0.62);
}

/** Schließen (t läuft 0 → 1): sobald die Form zur Pille geschrumpft ist, verbindet sie sich wieder (wie morph.ts). */
export function detachOut(t: number): number {
  return 1 - smooth((t - 0.35) / 0.5);
}

/** Weicher Übergang 0 → 1 (smootherstep: Anfang und Ende ohne Ruck). */
function smooth(x: number): number {
  const t = Math.min(1, Math.max(0, x));
  return t * t * t * (t * (t * 6 - 15) + 10);
}
