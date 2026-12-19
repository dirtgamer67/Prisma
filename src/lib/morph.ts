// Glas-Morph (nach dem Vorbild des alten „Glass Dock“): Aus dem angeklickten Knopf wächst ein
// LEERER Glas-Tropfen, wird zur Pille und verformt sich federnd zur Panel-Form; erst dann blendet
// der Inhalt ein. Schließen: Inhalt zuerst weg, dann schrumpft die Form zurück in den Knopf.
// Umgesetzt als clip-path: inset(…) am Panel – der Inhalt wird nie verzerrt. Reine Rechnung (getestet).


export interface MorphBox {
  /** inset-Werte in px (negativ = über das Panel hinaus, beim Nachfedern). */
  top: number;
  right: number;
  bottom: number;
  left: number;
  radius: number;
  /** Deckkraft des Inhalts 0..1. */
  content: number;
  /** Trennung vom Balken für den Hals (neck.ts): 0 = verbunden, 1 = getrennt. */
  detach: number;
}

export interface MorphSize {
  width: number;
  height: number;
  /** x des Knopfs, relativ zum Panel. */
  anchor: number;
  radius: number;
  /** Panel wächst nach unten (Suche oben am Bildschirm) statt nach oben. */
  fromTop?: boolean;
}

const DROP_W = 16; // Start: kleiner Tropfen über dem Knopf
const DROP_H = 10;
const LIFT_PX = 24; // so weit löst sich die Form unterwegs vom Balken

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
/** smootherstep: beginnt und endet ohne Ruck (auch die Beschleunigung ist 0). */
const smooth = (x: number) => {
  const t = clamp01(x);
  return t * t * t * (t * (t * 6 - 15) + 10);
};
/** Sanftes Nachfedern am Ende: 0 â†’ kleiner Buckel â†’ 0, ebenfalls ohne Ruck. */
const settle = (x: number) => {
  const t = clamp01(x);
  return Math.sin(Math.PI * t) * (1 - t) ** 2;
};

/**
 * Form im Moment `t` (0..1). Höhe und Breite laufen beide weich, die Höhe etwas voraus – so wird
 * aus dem Tropfen von selbst eine Pille und dann das Panel, ohne Phasen-Knick. `wobble` = Nachfedern.
 */
function shape(s: MorphSize, t: number, wobble: boolean) {
  const hp = smooth(t / 0.74) + (wobble ? 0.045 * settle((t - 0.45) / 0.55) : 0);
  const wp = smooth((t - 0.04) / 0.8) + (wobble ? 0.035 * settle((t - 0.55) / 0.45) : 0);
  const w = lerp(DROP_W, s.width, wp);
  const h = lerp(DROP_H, s.height, hp);
  const a = Math.min(s.width - DROP_W / 2, Math.max(DROP_W / 2, s.anchor));
  const cx = lerp(a, s.width / 2, smooth((t - 0.04) / 0.8));
  const round = Math.min(w, h) / 2;
  const radius = Math.min(round, lerp(round, s.radius, smooth((t - 0.2) / 0.6)));
  // Die Form hebt sanft vom Balken ab und setzt sich wieder – dazwischen zieht sich der Hals (neck.ts).
  const lift = s.fromTop ? 0 : Math.max(0, Math.min(LIFT_PX * Math.sin(Math.PI * smooth(t / 0.92)), s.height - h));
  return { x: cx - w / 2, y: s.fromTop ? 0 : s.height - h - lift, w, h, r: radius };
}

function toBox(s: MorphSize, sh: { x: number; y: number; w: number; h: number; r: number }, content: number, detach: number): MorphBox {
  return {
    top: sh.y,
    right: s.width - (sh.x + sh.w),
    bottom: s.height - (sh.y + sh.h),
    left: sh.x,
    radius: sh.r,
    content,
    detach,
  };
}

const DONE = (s: MorphSize): MorphBox => ({ top: 0, right: 0, bottom: 0, left: 0, radius: s.radius, content: 1, detach: 1 });

/** Öffnen, t = 0..1. */
export function morphIn(s: MorphSize, t: number): MorphBox {
  if (t >= 1) return DONE(s);
  return toBox(s, shape(s, t, true), smooth((t - 0.6) / 0.38), smooth(t / 0.78));
}

/** Schließen, u = 0..1 (0 = noch offen): Inhalt zuerst weg, dann schrumpft die Form weich zurück. */
export function morphOut(s: MorphSize, u: number): MorphBox {
  if (u <= 0) return DONE(s);
  return toBox(s, shape(s, 1 - smooth(u), false), 1 - smooth(u / 0.3), 1 - smooth((u - 0.35) / 0.5));
}

/** clip-path-Wert für eine Form. */
export function morphClip(b: MorphBox): string {
  const r = (v: number) => Math.round(v * 10) / 10;
  return `inset(${r(b.top)}px ${r(b.right)}px ${r(b.bottom)}px ${r(b.left)}px round ${r(b.radius)}px)`;
}

export function morphCss(b: MorphBox): string {
  const r = (v: number) => Math.round(v * 10) / 10;
  return `clip-path: inset(${r(b.top)}px ${r(b.right)}px ${r(b.bottom)}px ${r(b.left)}px round ${r(b.radius)}px); --content-o: ${r(b.content * 100) / 100};`;
}

/** Laufende Morphs pro Element – daraus rechnet clippedRect die sichtbare Form (das Auslesen des
 *  animierten clip-path aus getComputedStyle ist unzuverlässig). */
const running = new WeakMap<Element, { size: MorphSize; start: number; duration: number; leave: boolean }>();

/** Morph eines Elements beginnt jetzt (bubble.ts, glassShape.ts). */
export function trackMorph(el: Element, size: MorphSize, duration: number, leave: boolean) {
  running.set(el, { size, start: performance.now(), duration, leave });
}

/** Sichtbarer Teil eines Panels (Form des laufenden Morphs), in Bildschirm-Pixeln. */
export function clippedRect(el: Element): { x: number; y: number; width: number; height: number } {
  const r = el.getBoundingClientRect();
  const m = running.get(el);
  const t = m ? (performance.now() - m.start) / m.duration : 1;
  if (!m || t >= 1) {
    if (m && !m.leave) running.delete(el);
    if (m?.leave) return { x: r.left, y: r.top, width: 0, height: 0 }; // zugegangen
    return { x: r.left, y: r.top, width: r.width, height: r.height };
  }
  const b = m.leave ? morphOut(m.size, t) : morphIn(m.size, t);
  // Bildschirm-Pixel pro CSS-Pixel des Panels (falls es skaliert ist)
  const k = m.size.width > 0 ? r.width / m.size.width : 1;
  const x = r.left + b.left * k;
  const y = r.top + b.top * k;
  return { x, y, width: Math.max(0, r.right - b.right * k - x), height: Math.max(0, r.bottom - b.bottom * k - y) };
}

/** x-Mitte des zuletzt im Dock angeklickten Knopfs (für das Panel, das daraufhin aufgeht). */
let anchor: { x: number; at: number } | null = null;
export function setMorphAnchor(x: number) {
  anchor = { x, at: performance.now() };
}
export function morphAnchor(): number | null {
  return anchor && performance.now() - anchor.at < 1500 ? anchor.x : null;
}
