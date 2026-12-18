<script lang="ts">
  // Songtext feinjustieren (im Mini-Player): ‹ früher · Versatz (Klick = zurücksetzen) · › später.
  // Der Versatz gilt pro Lied und wird in settings.json gemerkt (nowPlaying.nudgeOffset).
  import type { NowPlaying } from "../nowPlaying.svelte";

  let { now }: { now: NowPlaying } = $props();

  const OFFSET_STEP_MS = 250;
  const offsetLabel = $derived(
    now.offsetMs === 0 ? "±0 s" : `${now.offsetMs > 0 ? "+" : "−"}${(Math.abs(now.offsetMs) / 1000).toLocaleString("de-DE")} s`,
  );

</script>

<div class="offset" role="group" aria-label="Songtext feinjustieren">
  <button class="nudge" title="Text früher (−0,25 s)" aria-label="Text früher" onclick={() => now.nudgeOffset(-OFFSET_STEP_MS)}>
    <svg viewBox="0 0 24 24"><path d="M15.4 6 9.4 12l6 6-1.4 1.4L6.6 12l7.4-7.4z" /></svg>
  </button>
  <button
    class="value"
    class:moved={now.offsetMs !== 0}
    title="Songtext-Versatz für dieses Lied – Klick setzt ihn zurück"
    aria-label="Songtext-Versatz {offsetLabel}, zurücksetzen"
    onclick={() => now.offsetMs !== 0 && now.nudgeOffset(-now.offsetMs)}
  >{offsetLabel}</button>
  <button class="nudge" title="Text später (+0,25 s)" aria-label="Text später" onclick={() => now.nudgeOffset(OFFSET_STEP_MS)}>
    <svg viewBox="0 0 24 24"><path d="M8.6 6 10 4.6l7.4 7.4-7.4 7.4L8.6 18l6-6z" /></svg>
  </button>
</div>

<style>
  /* Schmale Gruppe links neben dem Songtext-Knopf. */
  .offset {
    display: flex;
    align-items: center;
    height: 28px;
    margin-right: 4px;
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.07);
  }
  .nudge {
    width: 22px;
    height: 28px;
    padding: 0;
    color: rgba(255, 255, 255, 0.75);
    border-radius: 8px;
  }
  .nudge svg {
    width: 14px;
    height: 14px;
  }
  .nudge:hover {
    color: #fff;
    background: rgba(255, 255, 255, 0.1);
  }
  .value {
    width: auto;
    min-width: 46px;
    border-radius: 6px;
    padding: 0 2px;
    font: 600 11px/1 "Segoe UI Variable Text", "Segoe UI", sans-serif;
    font-variant-numeric: tabular-nums;
    color: rgba(255, 255, 255, 0.6);
  }
  .value.moved {
    color: color-mix(in srgb, var(--accent) 60%, white);
    cursor: pointer;
  }
  button {
    display: grid;
    place-items: center;
    border: none;
    background: none;
    cursor: pointer;
    transition: color 120ms ease, background 120ms ease;
  }
  svg {
    fill: currentColor;
  }
</style>
