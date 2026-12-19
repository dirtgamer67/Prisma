// Svelte-Aktion für Suche und Startmenü: meldet das Panel an Rust, damit das Fenster genau
// diese Form mit runden Ecken bekommt – das Acrylic-Glas dahinter (window_glass.rs) passt dann.

import { reportError, setGlassShape } from "./api";

export function glassShape(node: HTMLElement) {
  const send = () => {
    const r = node.getBoundingClientRect();
    setGlassShape({ x: r.left, y: r.top, width: r.width, height: r.height }).catch((err) => reportError("Fensterform", err));
  };
  const observer = new ResizeObserver(send);
  observer.observe(node);
  // Versteckte Fenster liefern oft noch keine Größe – beim Sichtbarwerden erneut melden.
  document.addEventListener("visibilitychange", send);
  window.addEventListener("focus", send);
  return {
    destroy() {
      observer.disconnect();
      document.removeEventListener("visibilitychange", send);
      window.removeEventListener("focus", send);
    },
  };
}
