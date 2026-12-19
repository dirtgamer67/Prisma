// Das Dock wackelt wie Gelee, wenn ein Panel abreißt oder eingesogen wird (Aufruf: PanelNeck).
// Web-Animation auf `scale` des Balkens, Ursprung unter dem Hals. Läuft innerhalb der Zeit, in der
// das Glas der Blase folgt (BUBBLE_FOLLOW_MS) – so wandert das echte Glas mit und landet danach
// wieder genau auf dem Balken.

export const BAR_WOBBLE_MS = 600;
const AMP = 0.09; // Höhe schwingt um bis zu 9 %, die Breite gegenläufig deutlich weniger

/** Schritte der Wackel-Animation: abklingendes Schwingen, startet und endet bei 1. */
export function barJellyFrames(steps = 36): Keyframe[] {
  const frames: Keyframe[] = [];
  for (let i = 0; i <= steps; i++) {
    const u = i / steps;
    const e = Math.exp(-3.5 * u) * Math.sin(2 * Math.PI * 2.4 * u) * (1 - u);
    const sx = 1 - AMP * 0.12 * e;
    const sy = 1 + AMP * e;
    frames.push({ scale: `${sx.toFixed(4)} ${sy.toFixed(4)}` });
  }
  return frames;
}

/** Balken wackeln lassen; `originX` = x relativ zum Balken (CSS-px). */
export function wobbleBar(bar: HTMLElement, originX: number) {
  if (document.documentElement.classList.contains("no-bubbles")) return;
  if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
  bar.style.transformOrigin = `${Math.round(originX)}px 100%`;
  bar.animate(barJellyFrames(), { duration: BAR_WOBBLE_MS, easing: "linear" });
}
