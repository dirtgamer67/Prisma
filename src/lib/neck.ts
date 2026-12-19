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
  const h = Math.max(4, g.bottom - g.top);
  // halbe Breite der Brücke (am Anfang): mindestens so breit wie die Pille, beim großen Panel bis 160 px
  const base = Math.min(Math.max(g.width * 0.85, 40), 220) / 2;
  const fillet = Math.min(44, h * 2.2 + 14); // wie weit der Hals oben/unten weich ausläuft
  const { cx, top: y1, bottom: y0 } = { cx: g.cx, top: g.top, bottom: g.bottom };
  if (p >= 1 || g.width <= 0) return { fill: "", edges: "" };

  if (p < BREAK_AT) {
    const q = p / BREAK_AT;
    const a = base * (1 - q * q * (3 - 2 * q)) ** 0.6; // Taille wird weich (smoothstep) schmaler, bleibt lange dick
    const ym = (y1 + y0) / 2;
    const side = (s: number) => {
      // s = -1 links, +1 rechts; von oben nach unten
      const x = (d: number) => r(cx + s * d);
      return `M ${x(a + fillet)} ${r(y1)} C ${x(a + fillet * 0.35)} ${r(y1)} ${x(a)} ${r(ym - h * 0.3)} ${x(a)} ${r(ym)} C ${x(a)} ${r(ym + h * 0.3)} ${x(a + fillet * 0.35)} ${r(y0)} ${x(a + fillet)} ${r(y0)}`;
    };
    const left = side(-1);
    const right = side(1);
    // Fläche: links runter, unten rüber, rechts hoch (rechte Seite rückwärts).
    const x = (d: number) => r(cx + d);
    const fill =
      `M ${x(-(a + fillet))} ${r(y1)} C ${x(-(a + fillet * 0.35))} ${r(y1)} ${x(-a)} ${r(ym - h * 0.3)} ${x(-a)} ${r(ym)}` +
      ` C ${x(-a)} ${r(ym + h * 0.3)} ${x(-(a + fillet * 0.35))} ${r(y0)} ${x(-(a + fillet))} ${r(y0)}` +
      ` L ${x(a + fillet)} ${r(y0)}` +
      ` C ${x(a + fillet * 0.35)} ${r(y0)} ${x(a)} ${r(ym + h * 0.3)} ${x(a)} ${r(ym)}` +
      ` C ${x(a)} ${r(ym - h * 0.3)} ${x(a + fillet * 0.35)} ${r(y1)} ${x(a + fillet)} ${r(y1)} Z`;
    return { fill, edges: `${left} ${right}` };
  }

  // Gerissen: zwei Nasen (am Panel nach unten, am Balken nach oben) ziehen sich zurück.
  const s = (p - BREAK_AT) / (1 - BREAK_AT);
  const shrink = Math.pow(1 - s, 1.5);
  const len = (h / 2) * shrink;
  const w = fillet * (0.4 + 0.6 * (1 - s));
  const x = (d: number) => r(cx + d);
  const nub = (y: number, dir: number) => {
    const tip = r(y + dir * len);
    return {
      fill: `M ${x(-w)} ${r(y)} C ${x(-w * 0.35)} ${r(y)} ${x(-w * 0.3)} ${tip} ${x(0)} ${tip} C ${x(w * 0.3)} ${tip} ${x(w * 0.35)} ${r(y)} ${x(w)} ${r(y)} Z`,
      edges: `M ${x(-w)} ${r(y)} C ${x(-w * 0.35)} ${r(y)} ${x(-w * 0.3)} ${tip} ${x(0)} ${tip} C ${x(w * 0.3)} ${tip} ${x(w * 0.35)} ${r(y)} ${x(w)} ${r(y)}`,
    };
  };
  if (len < 0.5) return { fill: "", edges: "" };
  const upper = nub(y1, 1);
  const lower = nub(y0, -1);
  return { fill: `${upper.fill} ${lower.fill}`, edges: `${upper.edges} ${lower.edges}` };
}

/** Öffnen: Trennung aus dem Fortschritt (0..1, wie morph.ts): Der Hals hält die Form lange am
 *  Balken, wird beim Aufgehen zur Taille, reißt und ist bei 85 % weg – alles ohne Ruck. */
export function detachIn(t: number): number {
  return smooth(t / 0.85);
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
