// Svelte-Aktion für Suche und Startmenü: meldet das Panel an Rust, damit das Acrylic-Glas
// dahinter (window_glass.rs) genau diese Form mit runden Ecken bekommt.
// Beim Zeigen des Fensters geht das Panel als Glas-Blase auf (bubble.ts); das Glas folgt dabei
// Bild für Bild der sichtbaren Größe – nie zwei Meldungen gleichzeitig.

import { bubbleIn, bubblesOff, frameCss } from "./bubble";
import { reportError, setGlassShape } from "./api";

export interface GlassShapeOptions {
  /** Ab wo die Blase wächst (CSS transform-origin), z. B. "24px 100%" = vom Start-Knopf. */
  origin?: string;
  /** Länge der Blasen-Animation; 0 = keine. */
  duration?: number;
  /** Ereignis „Fenster geöffnet“ von Rust (zuverlässiger als visibilitychange, das bei
   *  versteckten WebView-Fenstern nicht immer kommt). */
  opened?: (callback: () => void) => Promise<() => void>;
}

const SAMPLES = 24;

/** Schlüsselbilder für element.animate aus derselben Federung wie die Dock-Panels. */
function keyframes(): Keyframe[] {
  return Array.from({ length: SAMPLES + 1 }, (_, i) => {
    const css = frameCss(bubbleIn(i / SAMPLES));
    const opacity = /opacity: ([\d.]+)/.exec(css)?.[1] ?? "1";
    const transform = /transform: ([^;]+);/.exec(css)?.[1] ?? "none";
    return { opacity, transform };
  });
}

export function glassShape(node: HTMLElement, { origin = "50% 100%", duration = 520, opened }: GlassShapeOptions = {}) {
  let busy = false;
  const send = () => {
    const r = node.getBoundingClientRect();
    return setGlassShape({ x: r.left, y: r.top, width: r.width, height: r.height }).catch((err) => reportError("Fensterform", err));
  };

  let animation: Animation | null = null;
  const pop = () => {
    const still = duration <= 0 || bubblesOff();
    if (still) {
      void send();
      return;
    }
    animation?.cancel();
    node.style.transformOrigin = origin;
    const running = node.animate(keyframes(), { duration, easing: "linear" });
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
