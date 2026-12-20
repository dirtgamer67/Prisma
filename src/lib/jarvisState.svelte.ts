// Gemeinsamer Stand von Jarvis für Kugel und Panel im Dock.
// Den Pegel (bis 15×/s, nur beim Zuhören/Sprechen) schreibt er direkt als CSS-Variable `--jarvis-level`
// an die angemeldeten Elemente – ohne Svelte-Zustand, damit nicht 15×/s neu gerendert wird.
import * as api from "./api";
import { applyJarvisEvent, disconnectedJarvis, initialJarvis, type JarvisView } from "./jarvisEvents";

export function createJarvis() {
  let available = $state(false);
  let connected = $state(false);
  let view = $state<JarvisView>(initialJarvis());
  const levelTargets = new Set<HTMLElement>();

  function setLevel(value: number) {
    const level = Math.max(0, Math.min(1, value)).toFixed(3);
    for (const el of levelTargets) el.style.setProperty("--jarvis-level", level);
  }

  $effect(() => {
    api
      .jarvisStatus()
      .then((status) => {
        available = status.available;
        connected = status.connected;
      })
      .catch((err) => api.reportError("Jarvis-Status", err));
    const stopEvents = api.onJarvisEvent((event) => {
      if (event.name === "pegel") return setLevel(Number(event.args[0]) || 0);
      view = applyJarvisEvent(view, event);
      if (view.zustand !== "versteht" && view.zustand !== "spricht") setLevel(0);
    });
    const stopConnected = api.onJarvisConnected((on) => {
      connected = on;
      if (!on) {
        view = disconnectedJarvis(view);
        setLevel(0);
      }
    });
    return () => {
      for (const stop of [stopEvents, stopConnected]) stop.then((unlisten) => unlisten()).catch((err) => api.reportError("Jarvis abmelden", err));
    };
  });

  function act(action: api.JarvisAction, yes: boolean | null = null) {
    api.jarvisAction(action, yes).catch((err) => api.reportError(`Jarvis (${action})`, err));
  }

  return {
    get available() {
      return available;
    },
    get connected() {
      return connected;
    },
    get view() {
      return view;
    },
    act,
    /** Svelte-Aktion: Element bekommt `--jarvis-level` (0..1) für den Puls. */
    level(node: HTMLElement) {
      levelTargets.add(node);
      return { destroy: () => levelTargets.delete(node) };
    },
  };
}

export type Jarvis = ReturnType<typeof createJarvis>;
