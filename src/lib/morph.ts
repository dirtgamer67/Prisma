// Glas-Morph (nach dem Vorbild des alten „Glass Dock“): Aus dem angeklickten Knopf wächst ein
// LEERER Glas-Tropfen, wird zur Pille und verformt sich federnd zur Panel-Form; erst dann blendet
// der Inhalt ein. Schließen: Inhalt zuerst weg, dann schrumpft die Form zurück in den Knopf.
// Umgesetzt als clip-path: inset(…) am Panel; nur beim Überschwingen über die Endgröße hinaus
// streckt `scale` das Panel kurz wie Gelee. Reine Rechnung (getestet).


export interface MorphBox {
  /** inset-Werte in px (negativ = über das Panel hinaus, beim Nachfedern). */
  top: number;
  right: number;
  bottom: number;
  left: number;
  radius: number;
  /** Deckkraft des Inhalts 0..1. */
  content: number;
  /** Trennung vom Balken für den Hals (neckFlow.ts): 0 = verbunden, 1 = getrennt. */
  detach: number;
  /** So weit schwebt die Form über ihrem Platz (CSS `translate`, px). */
  lift: number;
  /** Gelee-Überschwingen über die Panel-Größe hinaus (CSS `scale`, 1 = keins). */
  scaleX: number;
  scaleY: number;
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
const LIFT_PX = 30; // so weit löst sich die Form unterwegs vom Balken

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
 * Gedämpfte Feder 0 → 1, die in Ruhe startet (Geschwindigkeit 0 – kein Ruck) und über 1 hinaus
 * schwingt. `zeta` = Dämpfung (kleiner = mehr Wackeln), `omega` = Tempo.
 */
export function springIn(t: number, zeta: number, omega: number): number {
  if (t <= 0) return 0;
  const wd = omega * Math.sqrt(1 - zeta * zeta);
  const v = 1 - Math.exp(-zeta * omega * t) * (Math.cos(wd * t) + ((zeta * omega) / wd) * Math.sin(wd * t));
  // letzte 15 % sanft genau auf 1 landen
  return v + (1 - v) * smooth((t - 0.85) / 0.15);
}

interface Shape {
  x: number;
  y: number;
  w: number;
  h: number;
  r: number;
  lift: number;
}

/**
 * Form im Moment `t` (0..1). Öffnen (`wobble`): Höhe und Breite sind Federn, die Breite startet
 * etwas später – so schwingen sie gegeneinander wie Gelee. Schließen: ruhig und weich.
 */
function shape(s: MorphSize, t: number, wobble: boolean): Shape {
  const hp = wobble ? smooth(t / 0.46) : smooth(t / 0.78);
  const wp = wobble ? smooth((t - 0.07) / 0.45) : smooth((t - 0.04) / 0.8);
  // Gelee: danach schwingt die Form 2–3 Mal abklingend nach, Höhe und Breite im Gegentakt.
  const j = wobble ? jelly(t) : 0;
  const w = lerp(DROP_W, s.width, wp) * (1 - JELLY_X * j);
  const h = lerp(DROP_H, s.height, hp) * (1 + JELLY_Y * j);
  const a = Math.min(s.width - DROP_W / 2, Math.max(DROP_W / 2, s.anchor));
  const cx = lerp(a, s.width / 2, wobble ? springIn(t, 0.6, 8) : smooth((t - 0.04) / 0.8));
  const round = Math.min(w, h) / 2;
  const radius = Math.min(round, lerp(round, s.radius, smooth((t - 0.2) / 0.6)));
  // Die Form hebt unterwegs vom Balken ab und plumpst zurück – dazwischen zieht sich der Hals.
  const lift = s.fromTop ? 0 : liftAt(t, wobble);
  return { x: cx - w / 2, y: s.fromTop ? 0 : s.height - h, w, h, r: radius, lift };
}

const JELLY_X = 0.09;
const JELLY_Y = 0.12;

/** Abklingendes Nachschwingen ab t = 0.36 (−1..1), endet genau bei t = 1 auf 0. */
export function jelly(t: number): number {
  const d = t - 0.36;
  if (d <= 0) return 0;
  const env = Math.exp(-4 * d) * (1 - smooth((t - 0.82) / 0.18)) * smooth(d / 0.06);
  return env * Math.sin(2 * Math.PI * 2.6 * d);
}

/** Abheben beim Öffnen: weich hoch, dann federnd zurück auf den Balken. Beim Schließen bleibt
 *  die Form unten – sie wird über den Hals ins Dock gesogen (neckFlow.ts). */
function liftAt(t: number, wobble: boolean): number {
  if (!wobble) return 0;
  if (t < 0.32) return LIFT_PX * smooth(t / 0.32);
  return Math.max(0, LIFT_PX * (1 - springIn((t - 0.32) / 0.68, 0.38, 9)));
}

function toBox(s: MorphSize, sh: Shape, content: number, detach: number): MorphBox {
  // Größer als das Panel geht per clip-path nicht – dann kurz strecken (Gelee).
  const scaleX = sh.w > s.width ? sh.w / s.width : 1;
  const scaleY = sh.h > s.height ? sh.h / s.height : 1;
  const w = Math.min(sh.w, s.width);
  const h = Math.min(sh.h, s.height);
  const x = Math.min(Math.max(sh.x + (sh.w - w) / 2, 0), s.width - w);
  const y = Math.min(Math.max(sh.y + (sh.h - h), 0), s.height - h);
  return {
    top: y,
    right: s.width - (x + w),
    bottom: s.height - (y + h),
    left: x,
    radius: Math.min(sh.r, w / 2, h / 2),
    content,
    detach,
    lift: sh.lift,
    scaleX,
    scaleY,
  };
}

const DONE = (s: MorphSize): MorphBox => ({ top: 0, right: 0, bottom: 0, left: 0, radius: s.radius, content: 1, detach: 1, lift: 0, scaleX: 1, scaleY: 1 });

/** Öffnen, t = 0..1. */
export function morphIn(s: MorphSize, t: number): MorphBox {
  if (t >= 1) return DONE(s);
  return toBox(s, shape(s, t, true), smooth((t - 0.42) / 0.35), smooth(t / 0.6));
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
const running = new WeakMap<Element, { size: MorphSize; start: number; duration: number; leave: boolean; progress?: number }>();

/** Panels, deren Öffnen angekündigt, aber noch nicht vermessen ist (bubble.ts misst erst kurz
 *  danach). Bis dahin ist von ihnen nichts zu sehen – sonst meldete das Glas für ein Bild das
 *  volle Panel (Aufblitzen vor der Blase). */
const pending = new WeakSet<Element>();

export function pendingMorph(el: Element) {
  pending.add(el);
}

/** Ankündigung zurücknehmen (Panel geht ohne Blase auf). */
export function cancelPendingMorph(el: Element) {
  pending.delete(el);
}

/** Morph eines Elements beginnt jetzt (bubble.ts, glassShape.ts). */
export function trackMorph(el: Element, size: MorphSize, duration: number, leave: boolean) {
  pending.delete(el);
  running.set(el, { size, start: performance.now(), duration, leave });
}

/** Fortschritt 0..1, den der Übergang gerade zeichnet (bubble.ts setzt ihn pro Bild). Hals,
 *  Glas und sichtbare Form lesen alle DIESEN Wert – mit eigenen Uhren lagen sie am Ende ein, zwei
 *  Bilder auseinander (der Hals verschwand vor der Blase → Flackern beim Schließen). */
export function setMorphProgress(el: Element, progress: number) {
  const m = running.get(el);
  if (m) m.progress = progress;
}

/** Fortschritt des laufenden Morphs (null = keiner). */
export function morphProgress(el: Element): number | null {
  const m = running.get(el);
  if (!m) return null;
  return m.progress ?? Math.min(1, (performance.now() - m.start) / m.duration);
}

/** Sichtbarer Teil eines Panels (Form des laufenden Morphs), in Bildschirm-Pixeln. */
export function clippedRect(el: Element): { x: number; y: number; width: number; height: number } {
  const { radius: _, ...rect } = clippedShape(el);
  return rect;
}

/** Wie `clippedRect`, dazu der Eckenradius der sichtbaren Form (für den Hals). */
export function clippedShape(el: Element): { x: number; y: number; width: number; height: number; radius: number } {
  const r = el.getBoundingClientRect();
  if (pending.has(el)) return { x: r.left + r.width / 2, y: r.bottom, width: 0, height: 0, radius: 0 };
  const m = running.get(el);
  const t = m ? (m.progress ?? (performance.now() - m.start) / m.duration) : 1;
  if (!m || t >= 1) {
    if (m && !m.leave) running.delete(el);
    const radius = m?.size.radius ?? 0;
    if (m?.leave) return { x: r.left, y: r.top, width: 0, height: 0, radius }; // zugegangen
    return { x: r.left, y: r.top, width: r.width, height: r.height, radius };
  }
  const b = m.leave ? morphOut(m.size, t) : morphIn(m.size, t);
  // Bildschirm-Pixel pro CSS-Pixel des Panels – waagrecht und senkrecht getrennt (Gelee-scale).
  const kx = m.size.width > 0 ? r.width / m.size.width : 1;
  const ky = m.size.height > 0 ? r.height / m.size.height : 1;
  const x = r.left + b.left * kx;
  const y = r.top + b.top * ky;
  return {
    x,
    y,
    width: Math.max(0, r.right - b.right * kx - x),
    height: Math.max(0, r.bottom - b.bottom * ky - y),
    radius: b.radius * Math.min(kx, ky),
  };
}

/** x-Mitte des zuletzt im Dock angeklickten Knopfs (für das Panel, das daraufhin aufgeht). */
let anchor: { x: number; at: number } | null = null;
export function setMorphAnchor(x: number) {
  anchor = { x, at: performance.now() };
}
export function morphAnchor(): number | null {
  return anchor && performance.now() - anchor.at < 1500 ? anchor.x : null;
}
