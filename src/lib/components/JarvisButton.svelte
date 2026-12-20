<script lang="ts">
  // Jarvis im Dock: kleine leuchtende Kugel neben der Lupe (wie Jarvis' eigene Kugel, nur klein).
  // Klick = sprechen (startet Jarvis, falls er nicht läuft), Doppelklick = stopp,
  // Rechtsklick = Jarvis-Fenster zeigen/verstecken. Hört er zu, denkt oder spricht er, geht das
  // Glas-Panel darüber von selbst auf.
  import { wantsPanel } from "../jarvisEvents";
  import type { Jarvis } from "../jarvisState.svelte";

  interface Props {
    jarvis: Jarvis;
    /** Panel öffnen (nur, wenn gerade kein anderes offen ist), x-Mitte der Kugel. */
    onopen: (centerX: number) => void;
  }
  let { jarvis, onopen }: Props = $props();

  let button = $state<HTMLButtonElement>();
  /** Klick wartet kurz, ob ein Doppelklick daraus wird (sonst spräche Jarvis los und stoppte gleich). */
  const DOUBLE_MS = 260;
  let clickTimer: ReturnType<typeof setTimeout> | undefined;

  const center = () => {
    const r = button?.getBoundingClientRect();
    return r ? r.left + r.width / 2 : 0;
  };

  function onclick() {
    clearTimeout(clickTimer);
    clickTimer = setTimeout(() => {
      jarvis.act("klick");
      onopen(center());
    }, DOUBLE_MS);
  }

  function ondblclick() {
    clearTimeout(clickTimer);
    jarvis.act("doppelklick");
  }

  function oncontextmenu(event: MouseEvent) {
    event.preventDefault();
    jarvis.act("fenster");
  }

  // Panel von selbst öffnen – nur beim Wechsel „ruhig → aktiv“, damit es nach dem Schließen nicht
  // sofort wieder aufspringt, solange Jarvis noch spricht.
  let wanted = false;
  $effect(() => {
    const now = wantsPanel(jarvis.view);
    if (now && !wanted) onopen(center());
    wanted = now;
  });

  const titles: Record<string, string> = {
    aus: "Jarvis starten",
    stumm: "Jarvis (Mikrofon aus)",
  };
</script>

<button
  bind:this={button}
  class="jarvis z-{jarvis.view.zustand}"
  class:off={!jarvis.connected}
  style:--jarvis-color={jarvis.view.farbe}
  use:jarvis.level
  aria-label="Jarvis"
  title="{titles[jarvis.view.zustand] ?? 'Jarvis'} · Klick: sprechen · Doppelklick: stopp · Rechtsklick: Fenster"
  {onclick}
  {ondblclick}
  {oncontextmenu}
>
  <span class="orb" aria-hidden="true"></span>
</button>

<style>
  .jarvis {
    --jarvis-level: 0;
    display: grid;
    place-items: center;
    align-self: center;
    width: 40px;
    height: 40px;
    border: 0;
    border-radius: 10px;
    background: transparent;
    cursor: default;
    transition: background 0.15s ease;
  }
  .jarvis:hover {
    background: rgba(255, 255, 255, 0.12);
  }
  /* Glaskugel: heller Kern in Jarvis' Farbe, Glanz oben links, Leuchten nach außen. */
  .orb {
    width: 22px;
    height: 22px;
    border-radius: 50%;
    background:
      radial-gradient(circle at 34% 28%, rgb(255 255 255 / 0.85) 0 9%, transparent 30%),
      radial-gradient(circle at 50% 55%, color-mix(in srgb, var(--jarvis-color) 55%, white) 0%, var(--jarvis-color) 45%, color-mix(in srgb, var(--jarvis-color) 35%, black) 100%);
    box-shadow:
      inset 0 -2px 4px rgb(0 0 0 / 0.35),
      0 0 calc(6px + var(--jarvis-level) * 14px) color-mix(in srgb, var(--jarvis-color) 70%, transparent);
    scale: calc(1 + var(--jarvis-level) * 0.22);
    transition: scale 0.07s linear, box-shadow 0.07s linear, filter 0.3s ease, opacity 0.3s ease;
  }
  /* Aus: matt und ohne Leuchten – ein Klick startet ihn. */
  .off .orb {
    filter: saturate(0.2) brightness(0.75);
    opacity: 0.75;
    box-shadow: inset 0 -2px 4px rgb(0 0 0 / 0.35);
  }
  .z-bereit .orb {
    animation: breathe 3.6s ease-in-out infinite;
  }
  .z-startet .orb {
    animation: breathe 1.2s ease-in-out infinite;
  }
  .z-denkt .orb {
    animation: think 1.1s linear infinite;
  }
  .z-stumm .orb {
    filter: saturate(0.35);
  }
  .z-fehler .orb {
    --jarvis-color: #f05252;
  }
  @keyframes breathe {
    50% {
      filter: brightness(1.18);
      box-shadow:
        inset 0 -2px 4px rgb(0 0 0 / 0.35),
        0 0 12px color-mix(in srgb, var(--jarvis-color) 70%, transparent);
    }
  }
  @keyframes think {
    0%,
    100% {
      scale: 0.92;
      filter: brightness(1);
    }
    50% {
      scale: 1.08;
      filter: brightness(1.35);
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .orb {
      animation: none !important;
      scale: 1;
    }
  }
</style>
