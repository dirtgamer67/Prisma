// Takt für die Hover-Vergrößerung, damit Glas und Leiste deckungsgleich bleiben.
//
// Problem: Die Leiste zeichnet die WebView, das Glas ist ein eigenes Fenster, das
// Rust verschiebt. Würde die Leiste sofort wachsen, hinkte das Glas ein paar Bilder
// hinterher. Deshalb pro Bild:
//   1. nächsten Zustand ausrechnen (Mausposition + Stärke 0…1),
//   2. `sync`: neue Leistengröße an Rust schicken → Glas wird verschoben,
//   3. erst danach `apply`: die Oberfläche zeichnet Icons und Leiste in dieser Größe.
// Steht alles still, läuft keine Schleife (kein Dauer-CPU).

export interface MotionFrame {
  /** Mausposition relativ zur Leiste (px) oder null. */
  pointerX: number | null;
  /** Stärke der Vergrößerung: 0 = aus, 1 = voll. */
  strength: number;
}

/** Bewegt `current` gleichmäßig Richtung `target`; volle Strecke dauert `durationMs`. */
export function stepStrength(current: number, target: number, dtMs: number, durationMs: number): number {
  const delta = dtMs / durationMs;
  return target > current ? Math.min(target, current + delta) : Math.max(target, current - delta);
}

export interface DockMotionOptions {
  /** So lange dauert das Ein-/Ausblenden der Vergrößerung. */
  durationMs: number;
  /** Glas auf diesen Zustand vorbereiten; das Promise endet, wenn Rust fertig ist. */
  sync: (frame: MotionFrame) => Promise<void>;
  /** Zustand in der Oberfläche anzeigen. */
  apply: (frame: MotionFrame) => void;
  requestFrame?: (callback: (time: number) => void) => number;
}

export function createDockMotion({ durationMs, sync, apply, requestFrame = requestAnimationFrame }: DockMotionOptions) {
  let inside = false;
  let pointerX: number | null = null;
  let strength = 0;
  let applied: MotionFrame = { pointerX: null, strength: 0 };
  let running = false;
  let busy = false;
  let lastTime: number | null = null;

  function kick() {
    if (running) return;
    running = true;
    lastTime = null;
    requestFrame(loop);
  }

  function loop(time: number) {
    const dt = lastTime === null ? 16 : Math.min(time - lastTime, 50);
    lastTime = time;
    strength = stepStrength(strength, inside ? 1 : 0, dt, durationMs);
    const frame: MotionFrame = { pointerX: strength > 0 ? pointerX : null, strength };
    if (frame.pointerX === applied.pointerX && frame.strength === applied.strength) {
      running = false; // nichts zu tun → Schleife schläft bis zur nächsten Mausbewegung
      return;
    }
    busy = true;
    sync(frame)
      .catch(() => {}) // Fehler meldet `sync` selbst; zeichnen trotzdem, sonst hängt das Dock
      .finally(() => {
        busy = false;
        applied = frame;
        apply(frame);
        requestFrame(loop);
      });
  }

  return {
    /** Maus über der Leiste bei `x` (px relativ zur Leiste). */
    move(x: number) {
      inside = true;
      pointerX = x;
      if (!busy) kick();
    },
    /** Maus hat die Leiste verlassen → Vergrößerung weich ausblenden. */
    leave() {
      inside = false;
      if (!busy) kick();
    },
    /** Sofort zurücksetzen (z. B. nach dem Spielmodus). */
    reset() {
      inside = false;
      strength = 0;
      pointerX = null;
      if (!busy) kick();
    },
  };
}
