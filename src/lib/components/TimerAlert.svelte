<script lang="ts">
  // „Timer abgelaufen“ – kleine Glas-Blase über der Dock-Mitte (Panel „alarm“).
  // Geht nach einer Minute von selbst zu; „+1 min“ startet einen kurzen Nachschlag.
  import { onMount } from "svelte";
  import { bubble } from "../bubble";
  import { liquidLight } from "../liquidLight";
  import { describeDuration } from "../timerFormat";
  import type { TimerState } from "../timerState.svelte";

  interface Props {
    timer: TimerState;
    durationMs: number;
    element?: HTMLDivElement;
    onlayout: () => void;
    onclose: () => void;
  }
  let { timer, durationMs, element = $bindable(), onlayout, onclose }: Props = $props();

  onMount(() => {
    onlayout();
    const auto = setTimeout(onclose, 60_000);
    return () => {
      clearTimeout(auto);
      queueMicrotask(onlayout);
    };
  });
</script>

<div
  class="alert lg"
  role="alertdialog"
  aria-label="Timer abgelaufen"
  use:liquidLight
  bind:this={element}
  in:bubble|global
  out:bubble|global={{ leave: true }}
  onintroend={onlayout}
>
  <span class="icon" aria-hidden="true">
    <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round">
      <circle cx="12" cy="13" r="8" /><path d="M12 9v4l2.5 2.5M9 2h6" />
    </svg>
  </span>
  <span class="text"><b>Timer abgelaufen</b><small>{describeDuration(durationMs)}</small></span>
  <button onclick={() => (timer.start(60_000), onclose())}>+1 min</button>
  <button class="ok" onclick={onclose}>OK</button>
</div>

<style>
  .alert {
    position: fixed;
    left: calc(50% - 170px);
    bottom: 82px;
    display: flex;
    align-items: center;
    gap: 12px;
    width: 340px;
    height: 60px;
    padding: 0 12px;
    box-sizing: border-box;
    color: #fff;
    font-family: "Segoe UI Variable Text", "Segoe UI", sans-serif;
    font-size: 13px;
    transform-origin: 50% 100%;
    pointer-events: auto;
  }
  .icon {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 50%;
    background: color-mix(in srgb, #6cb4ff 60%, transparent);
    box-shadow: inset 0 1px 0 rgb(255 255 255 / 0.45);
    animation: ring 1.2s ease-in-out 3;
  }
  @keyframes ring {
    0%, 100% { transform: rotate(0); }
    10%, 30% { transform: rotate(-14deg); }
    20%, 40% { transform: rotate(14deg); }
    50% { transform: rotate(0); }
  }
  .text {
    display: flex;
    flex: 1;
    flex-direction: column;
  }
  small {
    opacity: 0.7;
  }
  button {
    border: 0;
    color: inherit;
    font: inherit;
    cursor: default;
    padding: 6px 12px;
    border-radius: 10px;
    background: rgba(255, 255, 255, 0.12);
  }
  button:hover {
    background: rgba(255, 255, 255, 0.2);
  }
  .ok {
    font-weight: 600;
    background: color-mix(in srgb, #6cb4ff 60%, rgba(255, 255, 255, 0.12));
  }
  @media (prefers-reduced-motion: reduce) {
    .icon {
      animation: none;
    }
  }
</style>
