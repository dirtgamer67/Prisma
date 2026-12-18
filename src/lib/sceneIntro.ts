// Start-Animation des Musik-Modus: läuft, sobald das Video-Fenster sichtbar wird.
// Web-Animations-API statt neu einhängen – so lädt das Musikvideo nicht neu.
// Reihenfolge: Hintergrund zoomt aus dem Dunkeln, Leuchtrand blitzt auf,
// Uhr fällt von oben, Liste gleitet von links, Songtext steigt von unten auf.

export interface IntroLayers {
  backdrop: HTMLElement;
  glow: HTMLElement;
  clock: HTMLElement;
  queue: HTMLElement;
  lyrics: HTMLElement;
}

interface Step {
  layer: keyof IntroLayers;
  keyframes: Keyframe[];
  duration: number;
  delay: number;
}

const EASE_OUT = "cubic-bezier(0.16, 1, 0.3, 1)";

/** Die einzelnen Bewegungen (getrennt, damit man sie testen und feinjustieren kann). */
export const INTRO_STEPS: readonly Step[] = [
  {
    layer: "backdrop",
    keyframes: [
      { transform: "scale(1.15)", filter: "brightness(0) blur(2vmin)" },
      { transform: "scale(1)", filter: "brightness(1) blur(0)" },
    ],
    duration: 1400,
    delay: 0,
  },
  {
    layer: "glow",
    keyframes: [
      { opacity: 0, filter: "brightness(1)" },
      { opacity: 1, filter: "brightness(2.2)", offset: 0.45 },
      { opacity: 1, filter: "brightness(1)" },
    ],
    duration: 1600,
    delay: 150,
  },
  {
    layer: "clock",
    keyframes: [
      { opacity: 0, transform: "translateY(-8vh)", filter: "blur(1.5vh)" },
      { opacity: 1, transform: "none", filter: "none" },
    ],
    duration: 1000,
    delay: 300,
  },
  {
    layer: "queue",
    keyframes: [
      { opacity: 0, transform: "translateX(-6vw)" },
      { opacity: 1, transform: "none" },
    ],
    duration: 900,
    delay: 500,
  },
  {
    layer: "lyrics",
    keyframes: [
      { opacity: 0, transform: "translateY(5vh) scale(0.96)", filter: "blur(1vh)" },
      { opacity: 1, transform: "none", filter: "none" },
    ],
    duration: 1000,
    delay: 650,
  },
];

/** Spielt die Animation ab. Wer "Bewegung reduzieren" eingestellt hat, bekommt nichts. */
export function playSceneIntro(layers: Partial<IntroLayers>): void {
  if (window.matchMedia("(prefers-reduced-motion: reduce)").matches) return;
  for (const step of INTRO_STEPS) {
    layers[step.layer]?.animate(step.keyframes, {
      duration: step.duration,
      delay: step.delay,
      easing: EASE_OUT,
      fill: "backwards", // schon während der Wartezeit im Anfangszustand (unsichtbar)
    });
  }
}
