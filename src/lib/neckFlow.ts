// Ablauf des Halses zwischen Dock-Balken und Panel (Form: glassMerge.ts). Beim Öffnen steigt die
// Blase aus dem Balken, zwei Tropfen halten sie fest – einer hängt am Panel, einer sitzt auf dem
// Balken. Während die Blase abhebt, rücken die Tropfen auseinander, die Verbindung schnürt sich
// ein und reißt; die Reste werden mit einem kleinen Wippen eingesogen. Schließen: die Tropfen
// wachsen einander entgegen, verbinden sich und die Blase wird ins Dock gesogen. Reine Rechnung.

import type { MergeScene, RoundBox } from "./glassMerge";

/** Riss beim Öffnen (Anteil der Animation) – kurz nach dem höchsten Punkt der Blase (morph.ts). */
export const BREAK_TIME = 0.34;
/** So lange (Anteil) werden die Reste nach dem Riss eingesogen. */
const ABSORB = 0.3;

export interface NeckState {
  scene: MergeScene;
  /** Noch verbunden? (Wechsel auf false = Riss, dann wackelt der Balken.) */
  connected: boolean;
}

const clamp = (v: number, lo: number, hi: number) => Math.min(hi, Math.max(lo, v));
const smooth = (x: number) => {
  const t = clamp(x, 0, 1);
  return t * t * t * (t * (t * 6 - 15) + 10);
};

/** Einsaugen eines Tropfens (s = 0..1): 1 → sinkt ein → wippt kurz hoch → 0. */
export function absorb(s: number): number {
  const t = clamp(s, 0, 1);
  return (1 - t) ** 1.3 * (0.5 + 0.5 * Math.cos(Math.PI * 3 * t)) ** 1.2;
}

/** Wie weit (px) sich die Tropfenspitzen im Moment `t` noch nicht erreichen (negativ = überlappen). */
function tipGap(t: number, leave: boolean, r: number, bridge: number): number {
  const fat = -1.1 * r;
  const snap = bridge / 2 + 0.6;
  if (!leave) return fat + (snap - fat) * smooth(t / BREAK_TIME) ** 3;
  // Schließen: Tropfen wachsen einander entgegen und bleiben dick verbunden bis zum Schluss.
  return snap + 6 - (snap + 6 - fat) * smooth((t - 0.08) / 0.4);
}

/**
 * Form des Halses. `panel` = sichtbare Form der Blase, `bar` = Balken (beide Bildschirm-Pixel),
 * `t` = Fortschritt 0..1 (beim Schließen 0 = noch offen). `null` = kein Hals mehr.
 */
export function neckState(panel: RoundBox, bar: RoundBox, t: number, leave: boolean): NeckState | null {
  if (t >= 1 || panel.width < 1 || bar.width < 1) return null;
  const panelBottom = panel.y + panel.height;
  const gap = bar.y - panelBottom;
  if (gap < 0) return null;
  // Mitte der Blase, aber nie über das Balkenende hinaus.
  const cx = clamp(panel.x + panel.width / 2, bar.x + 12, bar.x + bar.width - 12);
  const ru = clamp(Math.min(panel.width * 0.2, panel.height * 0.7, panel.width / 2 - 1), 2.5, 18);
  const rl = Math.min(ru * 1.2, bar.height / 2);
  const fillet = clamp(ru, 6, 18);
  // Nie stärker als der Abstand Panel ↔ Balken – sonst verschmelzen ihre flachen Kanten auf
  // ganzer Breite (eine Wand statt eines Halses).
  let bridge = Math.min(clamp(ru * 1.3, 6, 22), gap * 0.95);

  let eu: number;
  let el: number;
  let connected: boolean;
  const after = (t - BREAK_TIME) / ABSORB;
  if (!leave && after > 0) {
    // Gerissen: die Reste ziehen sich zurück (bis knapp unter die Oberfläche, dann ist nichts mehr da).
    if (after >= 1) return null;
    const k = absorb(after);
    const atBreak = reachAt(gap, tipGap(BREAK_TIME, false, ru, bridge), ru, rl, fillet);
    eu = -fillet + (atBreak[0] + fillet) * k;
    el = -fillet + (atBreak[1] + fillet) * k;
    // Die Reste sollen sich nicht wieder finden, wenn die Blase zurückplumpst.
    bridge *= 1 - smooth(after / 0.4);
    connected = false;
  } else {
    const s = tipGap(t, leave, ru, bridge);
    [eu, el] = reachAt(gap, s, ru, rl, fillet);
    // Schließen: aus dem Nichts heraus wachsen.
    if (leave && t < 0.25) {
      const grow = smooth(t / 0.25);
      eu = -fillet + (eu + fillet) * grow;
      el = -fillet + (el + fillet) * grow;
    }
    connected = gap - eu - el < bridge / 2;
  }
  return {
    scene: {
      panel,
      bar,
      upper: { x: cx, y: panelBottom + eu - ru, r: ru },
      lower: { x: cx, y: bar.y - el + rl, r: rl },
      fillet,
      bridge,
    },
    connected,
  };
}

/** Wie weit die beiden Tropfen herausragen, damit zwischen ihren Spitzen `tip` px bleiben. Der
 *  untere gibt mehr her (das Glas kommt aus dem Balken); keiner löst sich von seiner Fläche. */
function reachAt(gap: number, tip: number, ru: number, rl: number, fillet: number): [number, number] {
  const total = Math.max(0, gap - tip);
  const maxU = 2 * ru + fillet / 2 - 1;
  const maxL = 2 * rl + fillet / 2 - 1;
  let eu = Math.min(total * 0.45, maxU);
  const el = Math.min(total - eu, maxL);
  eu = Math.min(total - el, maxU);
  return [eu, el];
}
