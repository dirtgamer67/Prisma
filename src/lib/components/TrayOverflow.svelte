<script lang="ts">
  // Überlauf-Panel der Tray-Icons: alle Icons, die in Windows nicht angeheftet sind.
  // Liegt über dem Pfeil „^“ im Dock; ein Klick auf ein Icon schließt es (wie bei Windows).
  import { liquidLight } from "../liquidLight";
  import { bubble } from "../bubble";
  import type { TrayState } from "../trayState.svelte";
  import TrayButton from "./TrayButton.svelte";

  interface Props {
    tray: TrayState;
    /** Mitte des Pfeils „^“ (x im Dock-Fenster). */
    centerX: number;
    element?: HTMLDivElement;
    onlayout: () => void;
    onclose: () => void;
  }
  let { tray, centerX, element = $bindable(), onlayout, onclose }: Props = $props();

  const items = $derived(tray.items.filter((item) => !item.promoted));
  const COLUMNS = 6;
  const CELL = 36;
  const PADDING = 8;
  const width = $derived(Math.min(items.length, COLUMNS) * CELL + PADDING * 2);
  const left = $derived(Math.max(8, Math.min(window.innerWidth - width - 8, centerX - width / 2)));

  // Alles weg (z. B. Programm beendet) → zu.
  $effect(() => {
    if (items.length === 0) onclose();
  });

  $effect(() => {
    if (!element) return;
    const observer = new ResizeObserver(() => onlayout());
    observer.observe(element);
    return () => observer.disconnect();
  });

</script>

<div
  class="overflow lg"
  use:liquidLight
  bind:this={element}
  style:left="{left}px"
  style:grid-template-columns="repeat({Math.min(items.length, COLUMNS)}, {CELL}px)"
  in:bubble|global
  out:bubble|global={{ leave: true }}
  onintroend={onlayout}
>
  {#each items as item (item.id)}
    <TrayButton {tray} {item} size={CELL} onclicked={onclose} />
  {/each}
</div>

<style>
  .overflow {
    position: fixed;
    bottom: 82px;
    display: grid;
    padding: 8px;
    /* Glas: Klasse „lg“ (styles/material.css), Unschärfe dahinter: panel_glass.rs. */
    pointer-events: auto;
    transform-origin: bottom center;
  }
</style>
