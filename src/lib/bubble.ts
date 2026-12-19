// Übergang der Panels über dem Dock (Liquid Glass, Vorbild: altes „Glass Dock“): Aus dem
// angeklickten Knopf wächst ein leerer Glas-Tropfen und verformt sich federnd zum Panel, dann
// blendet der Inhalt ein; beim Schließen umgekehrt (Rechnung: morph.ts). Nur clip-path und eine
// CSS-Variable – der Inhalt wird nie verzerrt. Das echte Glas dahinter folgt (glassFollow.ts).

import { cancelPendingMorph, morphAnchor, morphClip, morphIn, morphOut, pendingMorph, setMorphProgress, trackMorph, type MorphBox, type MorphSize } from "./morph";

/** Gedämpfte Feder 0 → 1 (schwingt einmal kurz über 1 hinaus). */
export function spring(t: number, damping: number, frequency: number): number {
  if (t <= 0) return 0;
  if (t >= 1) return 1;
  return 1 - Math.exp(-damping * t) * Math.cos(frequency * t);
}

/** Dauer Öffnen/Schließen (PanelNeck.svelte zeichnet den Hals genauso lange). */
export const BUBBLE_IN_MS = 1000;
export const BUBBLE_OUT_MS = 420;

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
  const fade = { duration: 120, css: (t: number) => `opacity: ${t};` };
  if (bubblesOff()) return fade;
  const anchor = morphAnchor();
  const ms = duration;
  if (!leave) pendingMorph(node); // bis zum Vermessen kein Glas in voller Größe melden
  // Erst messen, wenn das Panel wirklich im Layout steht (Svelte ruft die Funktion kurz danach
  // auf) – direkt beim Einhängen kann es noch 0 px breit sein, daraus wurde ein dünner „Strich“.
  return () => {
    const size = morphSize(node, anchor);
    if (size.width < 2 || size.height < 2) {
      cancelPendingMorph(node);
      return fade;
    }
    trackMorph(node, size, ms, leave);
    const anchorX = size.anchor + node.getBoundingClientRect().left; // Knopf in Bildschirm-x
    // Svelte: t läuft beim Öffnen 0 → 1, beim Schließen 1 → 0. Die Form wird in jedem Bild direkt
    // gesetzt (kein vorberechnetes CSS-keyframes – daraus wurde am Anfang ein dünner Strich).
    return {
      duration: ms,
      tick: (t: number) => {
        setMorphProgress(node, leave ? 1 - t : t);
        if (!leave && t >= 1) {
          node.style.removeProperty("clip-path");
          node.style.removeProperty("scale");
          node.style.removeProperty("translate");
          node.style.removeProperty("--content-o");
          node.classList.remove("morphing");
          node.querySelector(":scope > .morph-body")?.remove();
          return;
        }
        // Panels können während des Öffnens noch wachsen (Kontrollzentrum lädt die App-Liste
        // nach) – darum jedes Bild neu messen, sonst passt die Form nicht mehr zum Panel.
        size.width = node.offsetWidth;
        size.height = node.offsetHeight;
        size.anchor = anchorX - node.getBoundingClientRect().left;
        const b = leave ? morphOut(size, 1 - t) : morphIn(size, t);
        node.classList.add("morphing");
        node.style.clipPath = morphClip(b);
        node.style.transformOrigin = `${size.anchor}px 100%`;
        node.style.translate = b.lift > 0.05 ? `0 ${(-b.lift).toFixed(2)}px` : "";
        node.style.scale = b.scaleX === 1 && b.scaleY === 1 ? "" : `${b.scaleX.toFixed(4)} ${b.scaleY.toFixed(4)}`;
        node.style.setProperty("--content-o", String(Math.round(b.content * 1000) / 1000));
        placeBody(node, size, b);
      },
    };
  };
}

/** Glas-Körper genau in der sichtbaren Form (Klassen in material.css): trägt Tönung und
 *  Lichtkante, solange das Panel selbst vom clip-path beschnitten ist. */
function placeBody(node: HTMLElement, size: MorphSize, b: MorphBox) {
  let body = node.querySelector<HTMLElement>(":scope > .morph-body");
  if (!body) {
    body = document.createElement("span");
    body.className = "morph-body";
    body.setAttribute("aria-hidden", "true");
    body.innerHTML = '<span class="morph-rim"></span>';
    node.prepend(body);
  }
  const r = (v: number) => `${Math.round(v * 10) / 10}px`;
  body.style.left = r(b.left);
  body.style.top = r(b.top);
  body.style.width = r(Math.max(0, size.width - b.left - b.right));
  body.style.height = r(Math.max(0, size.height - b.top - b.bottom));
  body.style.borderRadius = r(b.radius);
}

/** So lange folgt das Glas der Bewegung (etwas länger als die längste Animation). */
export const BUBBLE_FOLLOW_MS = 1080;
