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
  /** Eckenradius der Form (Unterkante folgt ihm). */
  radius?: number;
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
  const half = g.width / 2;
  // Enden bleiben innerhalb der Form, am Balken etwas breiter wie ein Fuß.
  const topEnd = Math.min(Math.max(g.width * 0.45, 7), half - 0.5, 100);
  const botEnd = topEnd * 1.25 + 6;
  const { cx, bottom: y0 } = g;
  const x = (d: number) => r(cx + d);
  // Unterkante der Form an der Stelle d (folgt den runden Ecken – sonst klafft ein Spalt);
  // 1 px in die Form/den Balken hinein, damit keine Naht bleibt.
  const rr = Math.min(g.radius ?? 0, half);
  const formY = (d: number) => {
    const into = Math.abs(d) - (half - rr);
    const lift = into > 0 ? rr - Math.sqrt(Math.max(0, rr * rr - into * into)) : 0;
    return g.top - lift - 1;
  };
  const barY = y0 + 1;
  // Rand der Form zwischen -end und +end (von rechts nach links), als kurze Linien.
  const formEdge = (end: number) => {
    let d = "";
    for (let i = 1; i <= 8; i++) {
      const dx = end - (2 * end * i) / 8;
      d += ` L ${x(dx)} ${r(formY(dx))}`;
    }
    return d;
  };

  if (p < BREAK_AT) {
    const q = p / BREAK_AT;
    // dicke, runde Taille, die erst ganz am Ende abschnürt (wie ein Tropfen kurz vorm Abreißen)
    // Die Taille bleibt bis zum Riss rund (nie dünner als `aMin`) – sonst entsteht eine Spitze.
    const aMin = Math.max(3, topEnd * 0.16);
    const a = aMin + (topEnd * 0.64 - aMin) * (1 - q * q * q) ** 0.8;
    const ym = g.top + h * (0.5 + 0.12 * q); // Taille rutscht zum Balken hin
    const yt = formY(topEnd);
    // Der Hals verlässt die Form entlang ihres Randes (Tangente an der runden Ecke) – so schneidet
    // er nicht seitlich in die Form hinein und beide wirken wie ein Stück.
    const into = topEnd - (half - rr);
    const [tx, ty] = into > 0 && rr > 0 ? [Math.sqrt(Math.max(0, rr * rr - into * into)) / rr, into / rr] : [1, 0];
    const reach = Math.max(2, (topEnd - a) * 0.45);
    const c1x = (sgn: number) => x(sgn * (topEnd - tx * reach));
    const c1y = r(yt + ty * reach);
    const side = (sgn: number) =>
      `C ${c1x(sgn)} ${c1y} ${x(sgn * a)} ${r(ym - (ym - yt) * 0.55)} ${x(sgn * a)} ${r(ym)}` +
      ` C ${x(sgn * a)} ${r(ym + (barY - ym) * 0.55)} ${x(sgn * (a + (botEnd - a) * 0.3))} ${r(barY)} ${x(sgn * botEnd)} ${r(barY)}`;
    const sideUp = (sgn: number) =>
      `C ${x(sgn * (a + (botEnd - a) * 0.3))} ${r(barY)} ${x(sgn * a)} ${r(ym + (barY - ym) * 0.55)} ${x(sgn * a)} ${r(ym)}` +
      ` C ${x(sgn * a)} ${r(ym - (ym - yt) * 0.55)} ${c1x(sgn)} ${c1y} ${x(sgn * topEnd)} ${r(yt)}`;
    const fill = `M ${x(-topEnd)} ${r(yt)} ${side(-1)} L ${x(botEnd)} ${r(barY)} ${sideUp(1)}${formEdge(topEnd)} Z`;
    const edges = `M ${x(-topEnd)} ${r(yt)} ${side(-1)} M ${x(topEnd)} ${r(yt)} ${side(1)}`;
    return { fill, edges };
  }

  // Gerissen: zwei runde Tropfen (am Panel hängend, auf dem Balken sitzend) werden wieder
  // eingesogen – sie sinken ein, wippen einmal kurz hoch und verschwinden.
  const s = (p - BREAK_AT) / (1 - BREAK_AT);
  const k = absorb(s);
  const len = (h / 2) * k * 0.75;
  if (len < 0.4) return { fill: "", edges: "" };
  const drop = (base: (d: number) => number, dir: number, wide: number) => {
    // flacher = breiter (Gelee); nie schmaler als lang, damit die Kuppe rund bleibt
    const w = Math.max(wide * (0.5 + 0.5 * (1 - s)) * (1 + 0.35 * (1 - k)), len * 1.1);
    const tip = (d: number) => r(base(d) + dir * len);
    const side = (sgn: number) =>
      `C ${x(sgn * w)} ${r(base(sgn * w))} ${x(sgn * w)} ${r(base(sgn * w) + dir * len * 0.35)} ${x(sgn * w * 0.9)} ${r(base(sgn * w) + dir * len * 0.58)}` +
      ` C ${x(sgn * w * 0.75)} ${tip(0)} ${x(sgn * w * 0.45)} ${tip(0)} ${x(0)} ${tip(0)}`;
    const d = `M ${x(-w * 1.45)} ${r(base(-w * 1.45))} ${side(-1)}`;
    const back =
      ` C ${x(w * 0.45)} ${tip(0)} ${x(w * 0.75)} ${tip(0)} ${x(w * 0.9)} ${r(base(w) + dir * len * 0.58)}` +
      ` C ${x(w)} ${r(base(w) + dir * len * 0.35)} ${x(w)} ${r(base(w))} ${x(w * 1.45)} ${r(base(w * 1.45))}`;
    return { fill: `${d}${back} Z`, edges: `${d}${back}` };
  };
  const upper = drop(formY, 1, Math.min(topEnd * 0.42, 40, (half - 1) / 1.45));
  const lower = drop(() => barY, -1, Math.min(botEnd * 0.42, 46));
  return { fill: `${upper.fill} ${lower.fill}`, edges: `${upper.edges} ${lower.edges}` };
}

/** Einsaugen eines Tropfens (s = 0..1): 1 → sinkt ein → wippt kurz hoch → 0. */
export function absorb(s: number): number {
  const t = Math.min(1, Math.max(0, s));
  return (1 - t) ** 1.3 * (0.5 + 0.5 * Math.cos(Math.PI * 3 * t)) ** 1.2;
}

/** Riss beim Öffnen (Anteil der Animation). Danach bleibt Zeit fürs Einsaugen der Tropfen. */
export const BREAK_TIME = 0.42;

/** Öffnen: Die Brücke hält die Form, wird zur Taille und reißt bei `BREAK_TIME`; danach werden
 *  die Tropfen in ~40 % der Zeit eingesogen (das Wippen steckt in `absorb`). */
export function detachIn(t: number): number {
  if (t < BREAK_TIME) return BREAK_AT * smooth(t / BREAK_TIME);
  return Math.min(1, BREAK_AT + ((1 - BREAK_AT) * (t - BREAK_TIME)) / 0.4);
}

/** Schließen (t läuft 0 → 1): Tropfen wachsen aus Panel und Balken, verbinden sich zur Brücke,
 *  die bis zum Schluss dick bleibt – die Form wird mit ihr ins Dock gesogen. */
export function detachOut(t: number): number {
  if (t < 0.15) return 1;
  if (t < 0.45) return 1 - ((1 - BREAK_AT) * (t - 0.15)) / 0.3;
  return BREAK_AT * (1 - smooth((t - 0.45) / 0.4));
}

/** Weicher Übergang 0 → 1 (smootherstep: Anfang und Ende ohne Ruck). */
function smooth(x: number): number {
  const t = Math.min(1, Math.max(0, x));
  return t * t * t * (t * (t * 6 - 15) + 10);
}
