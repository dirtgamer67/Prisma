// Während ein Panel als Blase auf- oder zugeht, soll das echte Glas dahinter (panel_glass.rs)
// mitwachsen. Pro Bild wird die sichtbare Größe gemeldet – aber nie, solange die letzte Meldung
// noch unterwegs ist (sonst staut es sich, siehe dockMotion.ts). Danach eine Schlussmeldung
// ohne Animation, damit das Glas wieder genau hinter den Panels liegt.

export interface GlassFollow {
  /** Für `ms` Millisekunden jedem Bild folgen (verlängert eine laufende Verfolgung). */
  follow(ms: number): void;
  stop(): void;
  /** Läuft gerade eine Verfolgung? Dann sollen auch andere Meldungen die sichtbare Größe nehmen. */
  active(): boolean;
}

export function createGlassFollow(
  send: (animating: boolean) => Promise<unknown>,
  now: () => number = () => performance.now(),
  frame: (cb: () => void) => number = (cb) => requestAnimationFrame(cb),
): GlassFollow {
  let until = 0;
  let running = false;
  let busy = false;
  let stopped = false;

  const step = () => {
    if (stopped) return;
    if (now() >= until) {
      running = false;
      void send(false);
      return;
    }
    if (!busy) {
      busy = true;
      send(true).finally(() => (busy = false));
    }
    frame(step);
  };

  return {
    follow(ms) {
      stopped = false;
      until = Math.max(until, now() + ms);
      if (!running) {
        running = true;
        frame(step);
      }
    },
    stop() {
      stopped = true;
      running = false;
    },
    active: () => running,
  };
}
