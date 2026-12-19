// Svelte-Aktion für Suche und Startmenü: meldet das Panel an Rust, damit das Acrylic-Glas
// dahinter (window_glass.rs) genau diese Form mit runden Ecken bekommt.
// Beim Zeigen des Fensters wächst das Panel per Glas-Morph aus dem Knopf (morph.ts); das Glas
// folgt dabei Bild für Bild der sichtbaren Form – nie zwei Meldungen gleichzeitig.

import { bubblesOff, morphSize } from "./bubble";
import { reportError, setGlassShape } from "./api";
import { clippedRect, morphIn, trackMorph } from "./morph";

export interface GlassShapeOptions {
  /** x des Knopfs in px vom linken Panel-Rand (Standard: Mitte). */
  anchor?: number;
  /** Panel hängt oben am Bildschirm und wächst nach unten (Suche). */
  fromTop?: boolean;
  /** Länge der Blasen-Animation; 0 = keine. */
  duration?: number;
  /** Ereignis „Fenster geöffnet“ von Rust (zuverlässiger als visibilitychange, das bei
   *  versteckten WebView-Fenstern nicht immer kommt). */
  opened?: (callback: () => void) => Promise<() => void>;
}

const SAMPLES = 60;

/** Schlüsselbilder für element.animate – derselbe Morph wie bei den Dock-Panels. */
function keyframes(node: HTMLElement, anchor: number | undefined, fromTop: boolean, duration: number): Keyframe[] {
  const left = node.getBoundingClientRect().left;
  const size = morphSize(node, anchor === undefined ? null : left + anchor, fromTop);
  trackMorph(node, size, duration, false);
  return Array.from({ length: SAMPLES + 1 }, (_, i) => {
    const b = morphIn(size, i / SAMPLES);
    return {
      clipPath: `inset(${b.top}px ${b.right}px ${b.bottom}px ${b.left}px round ${b.radius}px)`,
      scale: `${b.scaleX} ${b.scaleY}`,
      translate: `0 ${-b.lift}px`,
      "--content-o": String(b.content),
    };
  });
}

export function glassShape(node: HTMLElement, { anchor, fromTop = false, duration = 520, opened }: GlassShapeOptions = {}) {
  let busy = false;
  const send = () => {
    return setGlassShape(clippedRect(node)).catch((err) => reportError("Fensterform", err));
  };

  let animation: Animation | null = null;
  const pop = () => {
    const still = duration <= 0 || bubblesOff();
    if (still) {
      void send();
      return;
    }
    animation?.cancel();
    node.classList.add("morphing");
    const running = node.animate(keyframes(node, anchor, fromTop, duration), { duration, easing: "linear" });
    const done = () => {
      if (animation === running) node.classList.remove("morphing");
    };
    running.finished.then(done, done);
    animation = running;
    const follow = () => {
      if (animation !== running) return;
      if (running.playState === "finished") {
        void send(); // Schluss: genau die Endform
        return;
      }
      if (!busy) {
        busy = true;
        send().finally(() => (busy = false));
      }
      requestAnimationFrame(follow);
    };
    requestAnimationFrame(follow);
  };

  const observer = new ResizeObserver(() => void send());
  observer.observe(node);
  // Versteckte Fenster liefern oft noch keine Größe – beim Sichtbarwerden erneut melden (und aufgehen).
  const onVisibility = () => {
    if (document.visibilityState === "visible" && !opened) pop();
    else void send();
  };
  // Doppelte Auslöser (Ereignis + Sichtbarkeit) kurz hintereinander nur einmal animieren.
  let lastPop = 0;
  const unlisten = opened?.(() => {
    const now = performance.now();
    if (now - lastPop < 300) return;
    lastPop = now;
    pop();
  });
  const onFocus = () => {
    if (!animation || animation.playState === "finished") void send();
  };
  document.addEventListener("visibilitychange", onVisibility);
  window.addEventListener("focus", onFocus);
  return {
    destroy() {
      observer.disconnect();
      animation?.cancel();
      document.removeEventListener("visibilitychange", onVisibility);
      window.removeEventListener("focus", onFocus);
      unlisten?.then((stop) => stop()).catch((err) => reportError("Fensterform", err));
    },
  };
}
