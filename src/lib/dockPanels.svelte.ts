// Welches Panel über dem Dock-Balken offen ist: Kontrollzentrum, Mini-Player oder Tray-Überlauf.
// Es ist immer höchstens EINS offen – darum ein einziger Wert statt drei Schalter.
// Klick außerhalb des Docks schließt es (Maus-Haken in Rust läuft nur, solange eins offen ist).
import * as api from "./api";
import type { BarRect } from "./types";

export type PanelName = "control" | "mini" | "tray";

interface Options {
  /** Gerade verdeckt (Fenster-Vorschau offen) → kein Panel zeigen. */
  blocked: () => boolean;
  /** Läuft Musik? Ohne Musik gibt es keinen Mini-Player. */
  hasMedia: () => boolean;
}

export function createDockPanels({ blocked, hasMedia }: Options) {
  let open = $state<PanelName | null>(null);
  /** Panel-Elemente (per bind:element gesetzt) – für den klickbaren Bereich. */
  const elements = $state<Partial<Record<PanelName, HTMLDivElement | undefined>>>({});
  /** Abstand des Kontrollzentrums vom rechten Rand (bündig mit dem Balken). */
  let controlRight = $state(12);
  /** Mitte des Pfeils „^“ – darüber steht der Tray-Überlauf. */
  let trayCenter = $state(0);

  const visible = $derived(open !== null && !blocked() && (open !== "mini" || hasMedia()) ? open : null);

  // Musik ganz aus → Mini-Player eingefahren lassen, bis wieder jemand klickt.
  $effect(() => {
    if (!hasMedia() && open === "mini") open = null;
  });

  $effect(() => {
    if (visible === null) return;
    api.watchOutsideClicks(true).catch((err) => api.reportError("Klick-Wächter an", err));
    const stop = api.onOutsideClick(() => (open = null));
    return () => {
      stop.then((unlisten) => unlisten()).catch((err) => api.reportError("Klick-Wächter abmelden", err));
      api.watchOutsideClicks(false).catch((err) => api.reportError("Klick-Wächter aus", err));
    };
  });

  function toggle(name: PanelName) {
    open = open === name ? null : name;
  }

  return {
    get open() {
      return open;
    },
    /** Das Panel, das gerade wirklich zu sehen ist (oder null). */
    get visible() {
      return visible;
    },
    get controlRight() {
      return controlRight;
    },
    get trayCenter() {
      return trayCenter;
    },
    elements,
    toggle,
    close(name: PanelName) {
      if (open === name) open = null;
    },
    toggleControl(barRight: number) {
      if (open !== "control") controlRight = Math.max(8, window.innerWidth - barRight);
      toggle("control");
    },
    toggleTray(centerX: number) {
      trayCenter = centerX;
      toggle("tray");
    },
    /** Klickbare Rechtecke der Panels (für die Fensterregion in Rust). */
    rects(): BarRect[] {
      const rects: BarRect[] = [];
      // Mini-Player zählt, solange er im DOM ist – auch beim Einfahren, sonst würde er abgeschnitten.
      const mini = elements.mini;
      if (mini) {
        const r = mini.getBoundingClientRect();
        rects.push({ x: r.left, y: r.top, width: r.width, height: r.height });
      }
      // Kontrollzentrum und Tray-Überlauf: Endgröße ohne die Ausfahr-Bewegung (offset* ignoriert
      // transform) – sonst bekäme Rust beim Öffnen ein kleineres Rechteck und schnitte den Rand ab.
      for (const el of [elements.control, elements.tray]) {
        if (el) rects.push({ x: el.offsetLeft, y: el.offsetTop, width: el.offsetWidth, height: el.offsetHeight });
      }
      return rects;
    },
  };
}

export type DockPanels = ReturnType<typeof createDockPanels>;
