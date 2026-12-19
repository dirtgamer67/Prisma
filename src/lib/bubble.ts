// Blasen-Übergang für die Panels über dem Dock (Liquid Glass): Das Panel löst sich als kleiner,
// runder Tropfen vom Balken, steigt auf und schwingt wie Gelee aus – Höhe und Breite federn
// leicht versetzt (gestreckt, dann gestaucht). Beim Schließen sinkt es schnell zurück ins Dock.
// Nur transform und opacity: läuft ohne Neuzeichnen auf der Grafikkarte.
// Das echte Glas dahinter folgt der sichtbaren Größe (glassFollow.ts).

/** Gedämpfte Feder 0 → 1 (schwingt einmal kurz über 1 hinaus). */
export function spring(t: number, damping: number, frequency: number): number {
  if (t <= 0) return 0;
  if (t >= 1) return 1;
  return 1 - Math.exp(-damping * t) * Math.cos(frequency * t);
}

export interface BubbleFrame {
  scaleX: number;
  scaleY: number;
  /** Abstand nach unten in px (0 = Endposition). */
  y: number;
  opacity: number;
}

/** Wie weit unter der Endposition die Blase startet (am Balken). */
export const RISE_PX = 26;

/** Dauer Öffnen/Schließen (PanelNeck.svelte zeichnet den Hals genauso lange). */
export const BUBBLE_IN_MS = 640;
export const BUBBLE_OUT_MS = 340;

/** Wie hoch die Blase über ihr Ziel hinausgezogen wird (dabei reißt der Hals, neck.ts). */
export const PULL_PX = 16;
const PULL_END = 0.7;

/**
 * Höhe über der Endposition beim Öffnen (positiv = tiefer): startet im Balken, wird hoch über
 * das Ziel gezogen (der Hals dehnt sich und reißt), fällt zurück und wippt kurz nach.
 */
export function riseIn(t: number): number {
  if (t >= 1) return 0;
  if (t < PULL_END) return RISE_PX * Math.exp(-9 * t) - PULL_PX * Math.sin((Math.PI * t) / PULL_END);
  // Nachwippen mit derselben Geschwindigkeit, mit der die Blase zurückfällt.
  const speed = (PULL_PX * Math.PI) / PULL_END;
  const w = 25;
  const d = t - PULL_END;
  return (speed / w) * Math.sin(w * d) * Math.exp(-10 * d);
}

/** Öffnen: t von 0 bis 1 (linear, die Federung steckt hier drin). */
export function bubbleIn(t: number): BubbleFrame {
  const tall = spring(t, 8, 10); // Höhe schießt zuerst hoch …
  const wide = spring((t - 0.06) / 0.94, 7, 7.5); // … die Breite folgt etwas später
  return {
    scaleX: 0.3 + 0.7 * wide,
    scaleY: 0.2 + 0.8 * tall,
    y: t >= 1 ? 0 : riseIn(t),
    opacity: Math.min(1, t * 5),
  };
}

/** Schließen: t von 1 bis 0, ohne Nachschwingen – zurück in den Tropfen. */
export function bubbleOut(t: number): BubbleFrame {
  const e = t * t; // erst langsam, dann schnell ins Dock
  return { scaleX: 0.55 + 0.45 * e, scaleY: 0.3 + 0.7 * e, y: (1 - e) * RISE_PX, opacity: Math.min(1, t * 2.5) };
}

export function frameCss(f: BubbleFrame): string {
  const r = (v: number) => Math.round(v * 1000) / 1000;
  return `opacity: ${r(f.opacity)}; transform: translateY(${r(f.y)}px) scale(${r(f.scaleX)}, ${r(f.scaleY)});`;
}

/** Ohne Blase: Windows „Animationen“ aus oder Schalter „Blasen-Animation“ aus (Klasse an <html>). */
export const bubblesOff = () =>
  (typeof matchMedia === "function" && matchMedia("(prefers-reduced-motion: reduce)").matches) ||
  (typeof document !== "undefined" && document.documentElement.classList.contains("no-bubbles"));

/** Svelte-Übergang: `in:bubble|global`, `out:bubble|global={{ leave: true }}`. */
export function bubble(_node: Element, { leave = false, duration }: { leave?: boolean; duration?: number } = {}) {
  duration ??= leave ? BUBBLE_OUT_MS : BUBBLE_IN_MS;
  if (bubblesOff()) return { duration: 120, css: (t: number) => `opacity: ${t};` };
  const frame = leave ? bubbleOut : bubbleIn;
  return { duration, css: (t: number) => frameCss(frame(t)) };
}

/** So lange folgt das Glas der Bewegung (etwas länger als die längste Animation). */
export const BUBBLE_FOLLOW_MS = 700;
