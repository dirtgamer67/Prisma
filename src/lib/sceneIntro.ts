// Start- und Schluss-Animation des Musik-Modus.
// Start: läuft, sobald das Video-Fenster sichtbar wird – Hintergrund zoomt aus dem Dunkeln,
// Leuchtrand glüht auf, Uhr schwebt von oben, Liste von links, Songtext von unten.
// Schluss: dasselbe rückwärts, danach versteckt die Seite das Fenster.
// Web-Animations-API statt neu einhängen – so lädt das Musikvideo nicht neu.
// Nur Durchsichtigkeit und Bewegung (keine Filter wie blur/brightness): die rechnet die
// Grafikkarte direkt, Filter auf bildschirmgroßen Ebenen ließen die Animation ruckeln.

export interface IntroLayers {
  backdrop: HTMLElement;
  glow: HTMLElement;
  clock: HTMLElement;
  queue: HTMLElement;
  lyrics: HTMLElement;
}

export interface Step {
  layer: keyof IntroLayers;
  /** Unsichtbarer Anfangszustand – die Animation läuft von hier zum Normalzustand. */
  hidden: Keyframe;
  /** Beim Einblenden kurz über das Ziel hinaus (z. B. Leuchtrand heller), optional. */
  peak?: Keyframe;
  duration: number;
  delay: number;
}

const SHOWN: Keyframe = { opacity: 1, transform: "none" };
/** Sehr weich auslaufend (easeOutQuint) – wirkt beim Ankommen wie Schweben. */
const EASE_IN_SCENE = "cubic-bezier(0.22, 1, 0.36, 1)";
/** Sanft anfahrend und weich endend (easeInOutSine) fürs Verschwinden. */
const EASE_OUT_SCENE = "cubic-bezier(0.37, 0, 0.63, 1)";

export const INTRO_STEPS: readonly Step[] = [
  {
    layer: "backdrop",
    hidden: { opacity: 0, transform: "scale(1.1)" },
    duration: 2400,
    delay: 0,
  },
  {
    layer: "glow",
    hidden: { opacity: 0, transform: "scale(1.04)" },
    peak: { opacity: 1, transform: "scale(0.995)", offset: 0.6 },
    duration: 2600,
    delay: 200,
  },
  {
    layer: "clock",
    hidden: { opacity: 0, transform: "translateY(-6vh) scale(0.97)" },
    duration: 1800,
    delay: 450,
  },
  {
    layer: "queue",
    hidden: { opacity: 0, transform: "translateX(-5vw)" },
    duration: 1700,
    delay: 750,
  },
  {
    layer: "lyrics",
    hidden: { opacity: 0, transform: "translateY(4vh) scale(0.97)" },
    duration: 1800,
    delay: 1000,
  },
];

/** Schluss: Vordergrund zuerst, Hintergrund zuletzt – wie die Start-Animation rückwärts. */
export const OUTRO_STEPS: readonly Step[] = [
  { layer: "lyrics", hidden: INTRO_STEPS[4].hidden, duration: 900, delay: 0 },
  { layer: "queue", hidden: INTRO_STEPS[3].hidden, duration: 900, delay: 100 },
  { layer: "clock", hidden: INTRO_STEPS[2].hidden, duration: 1000, delay: 200 },
  { layer: "glow", hidden: INTRO_STEPS[1].hidden, duration: 1000, delay: 350 },
  { layer: "backdrop", hidden: INTRO_STEPS[0].hidden, duration: 1200, delay: 400 },
];

/** Wie lange die Schluss-Animation insgesamt dauert (danach darf das Fenster weg). */
export const OUTRO_MS = Math.max(...OUTRO_STEPS.map((s) => s.delay + s.duration));

// Laufende Animationen – eine neue bricht die alte ab (z. B. schnell aus und wieder an).
let running: Animation[] = [];

function reducedMotion(): boolean {
  return window.matchMedia("(prefers-reduced-motion: reduce)").matches;
}

function stopRunning() {
  for (const animation of running) animation.cancel();
  running = [];
}

/** Start-Animation abspielen. Wer „Bewegung reduzieren“ eingestellt hat, bekommt nichts. */
export function playSceneIntro(layers: Partial<IntroLayers>): void {
  stopRunning();
  if (reducedMotion()) return;
  for (const step of INTRO_STEPS) {
    const keyframes = step.peak ? [step.hidden, step.peak, SHOWN] : [step.hidden, SHOWN];
    const animation = layers[step.layer]?.animate(keyframes, {
      duration: step.duration,
      delay: step.delay,
      easing: EASE_IN_SCENE,
      fill: "backwards", // schon während der Wartezeit unsichtbar
    });
    if (animation) running.push(animation);
  }
}

/** Schluss-Animation abspielen; erfüllt sich, wenn alles ausgeblendet ist. */
export function playSceneOutro(layers: Partial<IntroLayers>): Promise<void> {
  stopRunning();
  if (reducedMotion()) return Promise.resolve();
  for (const step of OUTRO_STEPS) {
    const animation = layers[step.layer]?.animate([SHOWN, step.hidden], {
      duration: step.duration,
      delay: step.delay,
      easing: EASE_OUT_SCENE,
      fill: "forwards", // unsichtbar bleiben, bis das Fenster versteckt ist
    });
    if (animation) running.push(animation);
  }
  return new Promise((resolve) => setTimeout(resolve, OUTRO_MS));
}
