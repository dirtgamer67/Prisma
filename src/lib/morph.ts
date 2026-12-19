// Glas-Morph (nach dem Vorbild des alten „Glass Dock“): Aus dem angeklickten Knopf wächst ein
// LEERER Glas-Tropfen, wird zur Pille und verformt sich federnd zur Panel-Form; erst dann blendet
// der Inhalt ein. Schließen: Inhalt zuerst weg, dann schrumpft die Form zurück in den Knopf.
// Umgesetzt als clip-path: inset(…) am Panel – der Inhalt wird nie verzerrt. Reine Rechnung (getestet).

import { spring } from "./bubble";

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

const PILL_W = 46;
const PILL_H = 58;
const GROW_END = 0.26; // bis hier: Tropfen → Pille

const clamp01 = (v: number) => Math.min(1, Math.max(0, v));
const lerp = (a: number, b: number, t: number) => a + (b - a) * t;
const easeOut = (t: number) => 1 - (1 - t) ** 3;
const easeInOut = (t: number) => (t < 0.5 ? 4 * t ** 3 : 1 - (-2 * t + 2) ** 3 / 2);

/** Rechteck der Form (links, oben, Breite, Höhe) im Panel. */
interface Shape {
  x: number;
  y: number;
  w: number;
  h: number;
  r: number;
}

function pill(s: MorphSize, grow: number): Shape {
  const w = lerp(18, PILL_W, grow);
  const h = lerp(6, PILL_H, grow);
  const a = Math.min(s.width - w / 2, Math.max(w / 2, s.anchor));
  return { x: a - w / 2, y: s.fromTop ? 0 : s.height - h, w, h, r: Math.min(w, h) / 2 };
}

function toBox(s: MorphSize, sh: Shape, content: number, detach: number): MorphBox {
  const { y } = sh;
  return {
    top: y,
    right: s.width - (sh.x + sh.w),
    bottom: s.height - (y + sh.h),
    left: sh.x,
    radius: sh.r,
    content,
    detach,
  };
}

/** Öffnen, t = 0..1. */
export function morphIn(s: MorphSize, t: number): MorphBox {
  if (t >= 1) return { top: 0, right: 0, bottom: 0, left: 0, radius: s.radius, content: 1, detach: 1 };
  const detach = clamp01(t / 0.6);
  if (t < GROW_END) return toBox(s, pill(s, easeOut(t / GROW_END)), 0, detach);
  const p = pill(s, 1);
  const u = (t - GROW_END) / (1 - GROW_END);
  const tall = spring(u, 6, 7.5); // Höhe etwas voraus …
  const wide = spring(u, 5.5, 6.5); // … die Breite gleich hinterher (wird kein dünner Stab)
  const w = lerp(p.w, s.width, wide);
  const h = lerp(p.h, s.height, tall);
  const cx = lerp(p.x + p.w / 2, s.width / 2, wide);
  const shape: Shape = { x: cx - w / 2, y: s.fromTop ? 0 : s.height - h, w, h, r: lerp(p.r, s.radius, clamp01(wide)) };
  return toBox(s, shape, clamp01((t - 0.62) / 0.3), detach);
}

/** Schließen, u = 0..1 (0 = noch offen). */
export function morphOut(s: MorphSize, u: number): MorphBox {
  if (u <= 0) return { top: 0, right: 0, bottom: 0, left: 0, radius: s.radius, content: 1, detach: 1 };
  const content = 1 - clamp01(u / 0.25);
  const detach = 1 - clamp01((u - 0.45) / 0.4);
  const p = pill(s, 1);
  if (u < 0.72) {
    const e = easeInOut(u / 0.72);
    const w = lerp(s.width, p.w, e);
    const h = lerp(s.height, p.h, e);
    const cx = lerp(s.width / 2, p.x + p.w / 2, e);
    return toBox(s, { x: cx - w / 2, y: s.fromTop ? 0 : s.height - h, w, h, r: lerp(s.radius, p.r, e) }, content, detach);
  }
  return toBox(s, pill(s, 1 - (u - 0.72) / 0.28), 0, detach);
}

export function morphCss(b: MorphBox): string {
  const r = (v: number) => Math.round(v * 10) / 10;
  return `clip-path: inset(${r(b.top)}px ${r(b.right)}px ${r(b.bottom)}px ${r(b.left)}px round ${r(b.radius)}px); --content-o: ${r(b.content * 100) / 100};`;
}

/** Sichtbarer Teil eines Panels (Ausschnitt aus clip-path: inset), in Bildschirm-Pixeln. */
export function clippedRect(el: Element): { x: number; y: number; width: number; height: number } {
  const r = el.getBoundingClientRect();
  const m = /inset\(([-\d.]+)px(?: ([-\d.]+)px)?(?: ([-\d.]+)px)?(?: ([-\d.]+)px)?/.exec(getComputedStyle(el).clipPath);
  if (!m) return { x: r.left, y: r.top, width: r.width, height: r.height };
  const top = Number(m[1]);
  const right = Number(m[2] ?? m[1]);
  const bottom = Number(m[3] ?? m[1]);
  const left = Number(m[4] ?? m[2] ?? m[1]);
  const x = r.left + Math.max(0, left);
  const y = r.top + Math.max(0, top);
  return { x, y, width: Math.max(0, r.right - Math.max(0, right) - x), height: Math.max(0, r.bottom - Math.max(0, bottom) - y) };
}

/** x-Mitte des zuletzt im Dock angeklickten Knopfs (für das Panel, das daraufhin aufgeht). */
let anchor: { x: number; at: number } | null = null;
export function setMorphAnchor(x: number) {
  anchor = { x, at: performance.now() };
}
export function morphAnchor(): number | null {
  return anchor && performance.now() - anchor.at < 1500 ? anchor.x : null;
}
