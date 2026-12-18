// Video-Knopf: Ist das Musikvideo als Desktop-Hintergrund eingeschaltet?
// Rust merkt es sich in settings.json ("musicVideo") und meldet jede Änderung an
// alle Fenster – so wissen Widget (Knopf) und Video-Seite immer dasselbe.
// Muss beim Erzeugen einer Komponente aufgerufen werden (nutzt $effect).

import * as api from "./api";

export interface VideoSwitch {
  readonly enabled: boolean;
  toggle(): void;
}

export function createVideoSwitch(): VideoSwitch {
  // Bis Rust antwortet: aus – sonst blitzt beim Start kurz ein Video auf.
  let enabled = $state(false);
  let heardEvent = false;

  $effect(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    api
      .onMusicVideoEnabled((next) => {
        heardEvent = true;
        enabled = next;
      })
      .then((fn) => (disposed ? fn() : (unlisten = fn)))
      .catch((err) => api.reportError("Video-Schalter abonnieren", err));
    api
      .getMusicVideoEnabled()
      .then((current) => !heardEvent && (enabled = current))
      .catch((err) => api.reportError("Video-Schalter laden", err));
    return () => {
      disposed = true;
      unlisten?.();
    };
  });

  return {
    get enabled() {
      return enabled;
    },
    toggle() {
      const next = !enabled;
      enabled = next; // Knopf reagiert sofort
      api.setMusicVideoEnabled(next).catch((err) => {
        enabled = !next;
        api.reportError("Musikvideo umschalten", err);
      });
    },
  };
}
