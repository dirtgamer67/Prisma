// Visualizer im Dock: Musik-Pegel (Ereignis `audio-levels`, ~30×/s) → CSS-Variablen am Balken.
// Direkt am Element gesetzt, kein Svelte-Zustand: so rechnet Svelte nicht 30-mal pro Sekunde neu.
import * as api from "./api";

/** Pegel 0..1 → weicher Wert für CSS (leise Stellen kaum, kräftige Schläge deutlich). */
export function shapeLevel(value: number): string {
  return Math.pow(Math.min(1, Math.max(0, value)), 1.6).toFixed(3);
}

/** Kommt so lange nichts mehr (Pause, Stille), geht der Rand zurück in Ruhe. */
const QUIET_MS = 600;

/** Svelte-Aktion: `use:dockPulse` am Balken. */
export function dockPulse(node: HTMLElement) {
  // Nur das Haupt-Dock pulsiert: jedes weitere Dock müsste sonst 30×/s neu gezeichnet werden.
  if (!api.isMainDock()) return {};
  let quietTimer: ReturnType<typeof setTimeout> | undefined;
  const calm = () => {
    node.classList.remove("live");
    for (const name of ["--bass", "--mid", "--high"]) node.style.setProperty(name, "0");
  };
  const stop = api.onAudioLevels((levels) => {
    node.style.setProperty("--bass", shapeLevel(levels.bass));
    node.style.setProperty("--mid", shapeLevel(levels.mid));
    node.style.setProperty("--high", shapeLevel(levels.high));
    node.classList.add("live");
    clearTimeout(quietTimer);
    quietTimer = setTimeout(calm, QUIET_MS);
  });
  return {
    destroy() {
      clearTimeout(quietTimer);
      stop.then((unlisten) => unlisten()).catch((err) => api.reportError("Visualizer abmelden", err));
    },
  };
}
