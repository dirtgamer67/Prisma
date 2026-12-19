<script lang="ts">
  // Läuft ein Timer, zeigt das Dock neben der Uhr eine kleine Glas-Pille mit Mini-Ring und
  // Restzeit. Klick öffnet die Timer-Ansicht im Kontrollzentrum. Zählt nur, solange sie da ist.
  import { formatTimer } from "../timerFormat";
  import type { TimerState } from "../timerState.svelte";

  let { timer, onclick }: { timer: TimerState; onclick: () => void } = $props();
  $effect(() => timer.watch());

  const R = 7;
  const C = 2 * Math.PI * R;
  const progress = $derived(timer.info.durationMs > 0 ? timer.remaining / timer.info.durationMs : 0);
</script>

<button
  class="pill"
  class:paused={!timer.info.running}
  title={timer.info.running ? "Timer läuft – Klick: Timer öffnen" : "Timer pausiert – Klick: Timer öffnen"}
  aria-label="Timer {formatTimer(timer.remaining)}"
  {onclick}
>
  <svg width="18" height="18" viewBox="0 0 18 18" aria-hidden="true">
    <circle cx="9" cy="9" r={R} class="track" />
    <circle cx="9" cy="9" r={R} class="ring" stroke-dasharray={C} stroke-dashoffset={C * (1 - progress)} />
  </svg>
  <span>{formatTimer(timer.remaining)}</span>
</button>

<style>
  .pill {
    display: flex;
    align-items: center;
    gap: 6px;
    height: 30px;
    margin: auto 2px;
    padding: 0 10px 0 7px;
    border: 0;
    border-radius: 15px;
    color: var(--text);
    font: 600 12.5px "Segoe UI Variable Text", "Segoe UI", sans-serif;
    font-variant-numeric: tabular-nums;
    cursor: default;
    /* kleine Glas-Kapsel im Balken */
    background: linear-gradient(180deg, rgb(255 255 255 / 0.22), rgb(255 255 255 / 0.06)), color-mix(in srgb, #6cb4ff 35%, transparent);
    box-shadow:
      inset 0 1px 0 rgb(255 255 255 / 0.4),
      inset 0 -1px 1px rgb(0 0 0 / 0.15);
    animation: appear 0.5s cubic-bezier(0.34, 1.56, 0.64, 1);
    transition: background 0.3s ease;
  }
  .pill.paused {
    background: linear-gradient(180deg, rgb(255 255 255 / 0.22), rgb(255 255 255 / 0.06)), color-mix(in srgb, #ffb84d 35%, transparent);
  }
  .pill:hover {
    filter: brightness(1.15);
  }
  svg {
    transform: rotate(-90deg);
  }
  circle {
    fill: none;
    stroke-width: 2.4;
  }
  .track {
    stroke: rgb(255 255 255 / 0.25);
  }
  .ring {
    stroke: #fff;
    stroke-linecap: round;
    transition: stroke-dashoffset 1s linear;
  }
  @keyframes appear {
    from {
      transform: scale(0.4);
      opacity: 0;
    }
  }
  @media (prefers-reduced-motion: reduce) {
    .pill {
      animation: none;
    }
  }
</style>
