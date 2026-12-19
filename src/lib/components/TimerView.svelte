<script lang="ts">
  // Timer im Kontrollzentrum: Glas-Ring mit Restzeit, Schnellwahl, Start/Pause, +1 min.
  // Der Timer selbst läuft in Rust (timer.rs) – das Panel darf zugehen.
  import { formatTimer, TIMER_PRESETS } from "../timerFormat";
  import type { TimerState } from "../timerState.svelte";

  let { timer }: { timer: TimerState } = $props();
  $effect(() => timer.watch());

  /** Eingestellte Minuten, solange kein Timer läuft. */
  let minutes = $state(5);
  const MIN = 60_000;
  const R = 52;
  const CIRCUMFERENCE = 2 * Math.PI * R;

  const shown = $derived(timer.active ? timer.remaining : minutes * MIN);
  const progress = $derived(timer.active && timer.info.durationMs > 0 ? timer.remaining / timer.info.durationMs : 1);

  function onWheel(event: WheelEvent) {
    if (timer.active) return;
    minutes = Math.min(600, Math.max(1, minutes + (event.deltaY < 0 ? 1 : -1)));
  }
</script>

<div class="timer">
  <div class="ring" onwheel={onWheel} title={timer.active ? undefined : "Mausrad: Minuten einstellen"}>
    <svg viewBox="0 0 120 120" aria-hidden="true">
      <circle class="track" cx="60" cy="60" r={R} />
      <circle
        class="progress"
        class:paused={timer.active && !timer.info.running}
        cx="60"
        cy="60"
        r={R}
        stroke-dasharray={CIRCUMFERENCE}
        stroke-dashoffset={CIRCUMFERENCE * (1 - progress)}
      />
    </svg>
    <div class="readout">
      <span class="time" role="timer">{formatTimer(shown)}</span>
      {#if !timer.active}
        <span class="steps">
          <button aria-label="Eine Minute weniger" onclick={() => (minutes = Math.max(1, minutes - 1))}>−</button>
          <button aria-label="Eine Minute mehr" onclick={() => (minutes = Math.min(600, minutes + 1))}>+</button>
        </span>
      {:else}
        <small>{timer.info.running ? "läuft" : "pausiert"}</small>
      {/if}
    </div>
  </div>

  {#if !timer.active}
    <div class="presets">
      {#each TIMER_PRESETS as preset (preset)}
        <button class:chosen={preset === minutes} onclick={() => (minutes = preset)}>{preset < 60 ? `${preset} min` : `${preset / 60} h`}</button>
      {/each}
    </div>
    <button class="primary" onclick={() => timer.start(minutes * MIN)}>Starten</button>
  {:else}
    <div class="actions">
      <button onclick={() => timer.reset()}>Abbrechen</button>
      <button onclick={() => timer.add(MIN)}>+1 min</button>
      {#if timer.info.running}
        <button class="primary" onclick={() => timer.pause()}>Pause</button>
      {:else}
        <button class="primary" onclick={() => timer.resume()}>Weiter</button>
      {/if}
    </div>
  {/if}
</div>

<style>
  .timer {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 10px;
  }
  button {
    border: 0;
    color: inherit;
    font: inherit;
    cursor: default;
    border-radius: 10px;
    background: rgba(255, 255, 255, 0.1);
    transition: background 0.15s ease, transform 0.15s ease;
  }
  button:hover {
    background: rgba(255, 255, 255, 0.18);
  }
  button:active {
    transform: scale(0.96);
  }
  .ring {
    position: relative;
    width: 136px;
    height: 136px;
  }
  svg {
    width: 100%;
    height: 100%;
    transform: rotate(-90deg);
  }
  circle {
    fill: none;
    stroke-width: 7;
  }
  .track {
    stroke: rgb(255 255 255 / 0.1);
  }
  /* Glas-Ring: heller Verlauf, weicher Schein; rückt jede Sekunde gleitend weiter */
  .progress {
    stroke: #8cc6ff;
    stroke-linecap: round;
    filter: drop-shadow(0 0 4px rgb(140 198 255 / 0.6));
    transition: stroke-dashoffset 1s linear, stroke 0.3s ease;
  }
  .progress.paused {
    stroke: #ffc46b;
    filter: drop-shadow(0 0 4px rgb(255 196 107 / 0.5));
  }
  .readout {
    position: absolute;
    inset: 0;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    gap: 2px;
  }
  .time {
    font: 300 30px Bahnschrift, "Segoe UI", sans-serif;
    font-variant-numeric: tabular-nums;
  }
  small {
    font-size: 11px;
    opacity: 0.7;
  }
  .steps {
    display: flex;
    gap: 6px;
  }
  .steps button {
    width: 26px;
    height: 22px;
    line-height: 1;
  }
  .presets {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 6px;
    width: 100%;
  }
  .presets button {
    padding: 5px 0;
    font-size: 12px;
  }
  .presets .chosen {
    background: color-mix(in srgb, #6cb4ff 55%, rgba(255, 255, 255, 0.1));
  }
  .actions {
    display: flex;
    gap: 8px;
    width: 100%;
  }
  .actions button {
    flex: 1;
    padding: 7px 0;
  }
  .primary {
    padding: 7px 0;
    width: 100%;
    font-weight: 600;
    background: color-mix(in srgb, #6cb4ff 60%, rgba(255, 255, 255, 0.12));
    box-shadow: inset 0 1px 0 rgb(255 255 255 / 0.35);
  }
  .primary:hover {
    background: color-mix(in srgb, #6cb4ff 75%, rgba(255, 255, 255, 0.12));
  }
</style>
