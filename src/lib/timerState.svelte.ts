// Gemeinsamer Stand des Timers (läuft in Rust, timer.rs) für Kachel, Timer-Ansicht und Dock.
// Herunterzählen: nur solange er läuft und jemand die Zeit anzeigt, einmal pro Sekunde.
import * as api from "./api";
import { remainingNow } from "./timerFormat";

export function createTimerState() {
  let info = $state<api.TimerInfo>({ durationMs: 0, remainingMs: 0, running: false, endsAtMs: null });
  let nowMs = $state(Date.now());
  let watchers = 0;
  let ticker: ReturnType<typeof setInterval> | undefined;

  const sync = () => {
    clearInterval(ticker);
    ticker = undefined;
    nowMs = Date.now();
    if (info.running && watchers > 0) ticker = setInterval(() => (nowMs = Date.now()), 1000);
  };

  api
    .getTimer()
    .then((value) => {
      info = value;
      sync();
    })
    .catch((err) => api.reportError("Timer lesen", err));
  const stop = api.onTimerChanged((value) => {
    info = value;
    sync();
  });

  function act(action: api.TimerAction, ms?: number) {
    api
      .timerAction(action, ms)
      .then((value) => {
        info = value;
        sync();
      })
      .catch((err) => api.reportError("Timer", err));
  }

  return {
    get info() {
      return info;
    },
    /** Restzeit jetzt (aktualisiert sich jede Sekunde, solange `watch` aktiv ist). */
    get remaining() {
      return remainingNow(info, nowMs);
    },
    /** Timer eingestellt (läuft oder pausiert)? */
    get active() {
      return info.durationMs > 0;
    },
    /** Svelte-$effect: `$effect(() => timer.watch())` – zählt herunter, solange die Anzeige da ist. */
    watch() {
      watchers++;
      sync();
      return () => {
        watchers--;
        sync();
      };
    },
    start: (ms: number) => act("start", ms),
    pause: () => act("pause"),
    resume: () => act("resume"),
    reset: () => act("reset"),
    add: (ms: number) => act("add", ms),
    destroy() {
      clearInterval(ticker);
      stop.then((unlisten) => unlisten()).catch((err) => api.reportError("Timer abmelden", err));
    },
  };
}

export type TimerState = ReturnType<typeof createTimerState>;
