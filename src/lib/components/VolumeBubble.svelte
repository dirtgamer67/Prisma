<script lang="ts">
  // Lautstärke-Blase: Mausrad auf dem Lautsprecher-Symbol zeigt kurz eine Glas-Kapsel mit dem
  // Pegel über dem Dock (Panel „volume“, geht nach 1,4 s von selbst zu – dockPanels.svelte.ts).
  import { onMount } from "svelte";
  import { bubble } from "../bubble";
  import SpeakerIcon from "./SpeakerIcon.svelte";

  interface Props {
    master: { volume: number; muted: boolean };
    right: number;
    element?: HTMLDivElement;
    onlayout: () => void;
  }
  let { master, right, element = $bindable(), onlayout }: Props = $props();

  onMount(() => {
    onlayout();
    return () => queueMicrotask(onlayout);
  });
  const percent = $derived(Math.round(master.volume * 100));
</script>

<div
  class="volume lg"
  role="status"
  aria-label="Lautstärke {percent} %"
  bind:this={element}
  style:right="{right + 70}px"
  in:bubble|global
  out:bubble|global={{ leave: true }}
  onintroend={onlayout}
>
  <SpeakerIcon volume={master.volume} muted={master.muted} />
  <span class="track"><span class="fill" style:width="{master.muted ? 0 : percent}%"></span></span>
  <span class="value">{percent}</span>
</div>

<style>
  .volume {
    position: fixed;
    bottom: 82px;
    display: flex;
    align-items: center;
    gap: 10px;
    width: 220px;
    height: 44px;
    padding: 0 14px;
    box-sizing: border-box;
    color: #fff;
    font: 600 13px "Segoe UI Variable Text", "Segoe UI", sans-serif;
    font-variant-numeric: tabular-nums;
    transform-origin: 80% 100%;
    pointer-events: none;
  }
  .track {
    flex: 1;
    height: 6px;
    border-radius: 3px;
    background: rgb(255 255 255 / 0.18);
    overflow: hidden;
  }
  .fill {
    display: block;
    height: 100%;
    border-radius: 3px;
    background: linear-gradient(90deg, #8cc6ff, #fff);
    box-shadow: 0 0 6px rgb(140 198 255 / 0.7);
    transition: width 0.12s ease;
  }
  .value {
    width: 26px;
    text-align: right;
  }
</style>
