<script lang="ts">
  // Zweite Kachel-Reihe im Kontrollzentrum: Kalender und Timer (gleiche Optik wie WLAN/Bluetooth).
  // Kalender: Klick = Monatsansicht. Timer: Klick = Start/Pause, Pfeil = Timer-Ansicht.
  import { isoWeek } from "../calendar";
  import { formatTimer } from "../timerFormat";
  import type { TimerState } from "../timerState.svelte";

  type View = "calendar" | "timer";
  let { timer, view, onview }: { timer: TimerState; view: string | null; onview: (view: View) => void } = $props();

  const today = new Date();
  const dateText = today.toLocaleDateString("de-DE", { weekday: "short", day: "numeric", month: "short" });
  $effect(() => timer.watch());

  function timerClick() {
    if (!timer.active) onview("timer");
    else if (timer.info.running) timer.pause();
    else timer.resume();
  }
</script>

<div class="tiles">
  <div class="tile" class:on={view === "calendar"}>
    <button class="main" title="Kalender" onclick={() => onview("calendar")}>
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
        <rect x="3" y="5" width="18" height="16" rx="3" /><path d="M3 10h18M8 3v4M16 3v4" />
      </svg>
      <span class="tile-text"><b>{dateText}</b><small>KW {isoWeek(today)}</small></span>
    </button>
    <button class="more" class:open={view === "calendar"} title="Kalender" aria-label="Kalender" onclick={() => onview("calendar")}>›</button>
  </div>
  <div class="tile" class:on={timer.info.running} class:paused={timer.active && !timer.info.running}>
    <button
      class="main"
      title={!timer.active ? "Timer stellen" : timer.info.running ? "Timer anhalten" : "Timer fortsetzen"}
      onclick={timerClick}
    >
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
        <circle cx="12" cy="13" r="8" /><path d="M12 9v4l2.5 2.5M9 2h6" />
      </svg>
      <span class="tile-text">
        <b class:digits={timer.active}>{timer.active ? formatTimer(timer.remaining) : "Timer"}</b>
        <small>{!timer.active ? "Bereit" : timer.info.running ? "Läuft" : "Pausiert"}</small>
      </span>
    </button>
    <button class="more" class:open={view === "timer"} title="Timer" aria-label="Timer" onclick={() => onview("timer")}>›</button>
  </div>
</div>

<style>
  .tiles {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  .tile {
    display: flex;
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.08);
    overflow: hidden;
    transition: background 0.2s ease;
  }
  .tile.on {
    background: color-mix(in srgb, #6cb4ff 55%, rgba(255, 255, 255, 0.1));
  }
  .tile.paused {
    background: color-mix(in srgb, #ffb84d 40%, rgba(255, 255, 255, 0.1));
  }
  button {
    border: 0;
    color: inherit;
    font: inherit;
    background: transparent;
    cursor: default;
    transition: background 0.15s ease;
  }
  button:hover {
    background: rgba(255, 255, 255, 0.1);
  }
  .main {
    display: flex;
    flex: 1;
    align-items: center;
    gap: 10px;
    min-width: 0;
    padding: 10px 6px 10px 10px;
    text-align: left;
  }
  .more {
    flex: none;
    width: 26px;
    border-left: 1px solid rgba(255, 255, 255, 0.12);
    font-size: 18px;
  }
  .more.open {
    background: rgba(255, 255, 255, 0.16);
  }
  .tile-text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .tile-text b,
  .tile-text small {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .digits {
    font-variant-numeric: tabular-nums;
  }
  .tile-text small {
    opacity: 0.75;
  }
</style>
