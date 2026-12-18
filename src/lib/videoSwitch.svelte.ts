// Schalter, die Rust in settings.json merkt und an alle Fenster meldet – so wissen
// Dock (Widget, Mini-Player) und Video-Seite immer dasselbe:
// - Musik-Modus ("musicVideo", Video-Knopf)
// - Songtext anzeigen ("showLyrics", Songtext-Knopf im Mini-Player)
// Muss beim Erzeugen einer Komponente aufgerufen werden (nutzt $effect).

import type { UnlistenFn } from "@tauri-apps/api/event";
import * as api from "./api";

export interface SettingSwitch {
  readonly enabled: boolean;
  toggle(): void;
}
/** Alter Name, bleibt für bestehende Stellen. */
export type VideoSwitch = SettingSwitch;

interface SwitchSource {
  name: string;
  /** Wert, bis Rust antwortet. */
  initial: boolean;
  get: () => Promise<boolean>;
  set: (value: boolean) => Promise<void>;
  listen: (callback: (value: boolean) => void) => Promise<UnlistenFn>;
}

function createSwitch(source: SwitchSource): SettingSwitch {
  let enabled = $state(source.initial);
  let heardEvent = false;

  $effect(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    source
      .listen((next) => {
        heardEvent = true;
        enabled = next;
      })
      .then((fn) => (disposed ? fn() : (unlisten = fn)))
      .catch((err) => api.reportError(`${source.name} abonnieren`, err));
    source
      .get()
      .then((current) => !heardEvent && (enabled = current))
      .catch((err) => api.reportError(`${source.name} laden`, err));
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
      source.set(next).catch((err) => {
        enabled = !next;
        api.reportError(`${source.name} umschalten`, err);
      });
    },
  };
}

/** Musik-Modus an/aus. Bis Rust antwortet: aus – sonst blitzt beim Start kurz ein Video auf. */
export function createVideoSwitch(): SettingSwitch {
  return createSwitch({
    name: "Video-Schalter",
    initial: false,
    get: api.getMusicVideoEnabled,
    set: api.setMusicVideoEnabled,
    listen: api.onMusicVideoEnabled,
  });
}

/** Songtext an/aus. Bis Rust antwortet: an (Standard). */
export function createLyricsSwitch(): SettingSwitch {
  return createSwitch({
    name: "Songtext-Schalter",
    initial: true,
    get: api.getLyricsVisible,
    set: api.setLyricsVisible,
    listen: api.onLyricsVisible,
  });
}
