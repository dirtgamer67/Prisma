// Welches Panel über dem Dock-Balken offen ist: Kontrollzentrum, Mini-Player, Tray-Überlauf oder Glas-Menü.
// Es ist immer höchstens EINS offen – darum ein einziger Wert statt drei Schalter.
// Klick außerhalb des Docks schließt es (Maus-Haken in Rust läuft nur, solange eins offen ist).
import * as api from "./api";
import type { BarRect } from "./types";
import { clippedRect } from "./morph";

export type PanelName = "control" | "mini" | "tray" | "menu" | "alarm" | "volume" | "jarvis";
/** Ansicht, mit der das Kontrollzentrum aufgehen soll (Klick auf Uhr = Kalender, Timer-Pille = Timer). */
export type ControlView = "calendar" | "timer" | null;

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
  /** Mitte der Jarvis-Kugel – darüber steht ihr Panel. */
  let jarvisCenter = $state(0);
  /** Glas-Menü: für welches Dock-Icon (Pfad) und über welcher Stelle. */
  let menuPath = $state<string | null>(null);
  let menuAnchor = $state(0);
  /** Timer abgelaufen: wie lang er war (für die Ablauf-Blase). */
  let alarmMs = $state(0);
  /** Gewünschte Ansicht beim Öffnen; `n` zählt hoch, damit dieselbe Bitte erneut ankommt. */
  let controlRequest = $state<{ view: ControlView; n: number }>({ view: null, n: 0 });
  let volumeTimer: ReturnType<typeof setTimeout> | undefined;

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
    get jarvisCenter() {
      return jarvisCenter;
    },
    /** Jarvis-Panel öffnen – aber kein anderes offenes Panel verdrängen (Jarvis meldet sich von selbst). */
    openJarvis(centerX: number) {
      if (open !== null && open !== "jarvis") return;
      jarvisCenter = centerX;
      open = "jarvis";
    },
    get menuPath() {
      return menuPath;
    },
    get menuAnchor() {
      return menuAnchor;
    },
    get alarmMs() {
      return alarmMs;
    },
    /** Timer abgelaufen → Glas-Blase über dem Dock (ersetzt ein offenes Panel). */
    openAlarm(durationMs: number) {
      alarmMs = durationMs;
      open = "alarm";
    },
    elements,
    toggle,
    close(name: PanelName) {
      if (open === name) open = null;
    },
    get controlRequest() {
      return controlRequest;
    },
    /** Kontrollzentrum auf/zu. Uhr/Timer-Pille schalten ein offenes Panel nur auf ihre Ansicht um;
     *  das Lautsprecher-Symbol (ohne Ansicht) schließt immer. */
    toggleControl(barRight: number, view: ControlView = null) {
      if (open === "control" && (view === null || controlRequest.view === view)) {
        open = null;
        return;
      }
      if (open !== "control") controlRight = Math.max(8, window.innerWidth - barRight);
      controlRequest = { view, n: controlRequest.n + 1 };
      open = "control";
    },
    /** Mausrad auf dem Lautsprecher: kurz die Lautstärke-Blase zeigen (nur wenn sonst nichts offen ist). */
    flashVolume(barRight: number) {
      if (open !== null && open !== "volume") return;
      controlRight = Math.max(8, window.innerWidth - barRight);
      open = "volume";
      clearTimeout(volumeTimer);
      volumeTimer = setTimeout(() => {
        if (open === "volume") open = null;
      }, 1400);
    },
    /** Rechtsklick auf ein Icon: Menü dort öffnen; nochmal auf dasselbe Icon schließt es. */
    toggleMenu(path: string, centerX: number) {
      if (open === "menu" && menuPath === path) {
        open = null;
        return;
      }
      menuPath = path;
      menuAnchor = centerX;
      open = "menu";
    },
    toggleTray(centerX: number) {
      trayCenter = centerX;
      toggle("tray");
    },
    /** Klickbare Rechtecke der Panels (für die Fensterregion in Rust). */
    rects(): BarRect[] {
      const rects: BarRect[] = [];
      // Alle Panels zählen, solange sie im DOM sind (auch beim Einfahren), mit ihrer Endgröße ohne
      // die Ausfahr-Bewegung (offset* ignoriert transform) – sonst bekäme Rust beim Öffnen ein
      // kleineres Rechteck, schnitte den Rand ab und legte das Glas (panel_glass.rs) daneben.
      for (const el of [elements.mini, elements.control, elements.tray, elements.menu, elements.alarm, elements.volume, elements.jarvis]) {
        if (el) rects.push({ x: el.offsetLeft, y: el.offsetTop, width: el.offsetWidth, height: el.offsetHeight });
      }
      return rects;
    },
    /** Panels, wie sie gerade zu sehen sind – mit Blasen-Bewegung (getBoundingClientRect beachtet transform). */
    visibleRects(): BarRect[] {
      const rects: BarRect[] = [];
      for (const el of [elements.mini, elements.control, elements.tray, elements.menu, elements.alarm, elements.volume, elements.jarvis]) {
        if (!el) continue;
        const r = clippedRect(el); // sichtbare Form während des Glas-Morphs
        if (r.width > 1 && r.height > 1) rects.push(r);
      }
      return rects;
    },
  };
}

export type DockPanels = ReturnType<typeof createDockPanels>;
