// Übergang der Panels über dem Dock (Liquid Glass, Vorbild: altes „Glass Dock“): Aus dem
// angeklickten Knopf wächst ein leerer Glas-Tropfen und verformt sich federnd zum Panel, dann
// blendet der Inhalt ein; beim Schließen umgekehrt (Rechnung: morph.ts). Nur clip-path und eine
// CSS-Variable – der Inhalt wird nie verzerrt. Das echte Glas dahinter folgt (glassFollow.ts).

import { morphAnchor, morphCss, morphIn, morphOut, type MorphSize } from "./morph";

/** Gedämpfte Feder 0 → 1 (schwingt einmal kurz über 1 hinaus). */
export function spring(t: number, damping: number, frequency: number): number {
  if (t <= 0) return 0;
  if (t >= 1) return 1;
  return 1 - Math.exp(-damping * t) * Math.cos(frequency * t);
}

/** Dauer Öffnen/Schließen (PanelNeck.svelte zeichnet den Hals genauso lange). */
export const BUBBLE_IN_MS = 560;
export const BUBBLE_OUT_MS = 320;

/** Ohne Blase: Windows „Animationen“ aus oder Schalter „Blasen-Animation“ aus (Klasse an <html>). */
export const bubblesOff = () =>
  (typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches) ||
  (typeof document !== "undefined" && document.documentElement.classList.contains("no-bubbles"));

/** Größe, Ecken und Knopf-Position eines Panels für den Morph. */
export function morphSize(node: HTMLElement, anchorX: number | null, fromTop = false): MorphSize {
  const left = node.getBoundingClientRect().left;
  const width = node.offsetWidth;
  return {
    width,
    height: node.offsetHeight,
    anchor: (anchorX ?? left + width / 2) - left,
    radius: parseFloat(getComputedStyle(node).borderTopLeftRadius) || 18,
    fromTop,
  };
}

/** Svelte-Übergang: `in:bubble|global`, `out:bubble|global={{ leave: true }}`. */
export function bubble(node: HTMLElement, { leave = false, duration }: { leave?: boolean; duration?: number } = {}) {
  duration ??= leave ? BUBBLE_OUT_MS : BUBBLE_IN_MS;
  if (bubblesOff()) return { duration: 120, css: (t: number) => `opacity: ${t};` };
  const size = morphSize(node, morphAnchor());
  // Svelte: t läuft beim Öffnen 0 → 1, beim Schließen 1 → 0.
  return {
    duration,
    css: (t: number) => morphCss(leave ? morphOut(size, 1 - t) : morphIn(size, t)),
    tick: (t: number) => node.classList.toggle("morphing", leave || t < 1),
  };
}

/** So lange folgt das Glas der Bewegung (etwas länger als die längste Animation). */
export const BUBBLE_FOLLOW_MS = 640;
