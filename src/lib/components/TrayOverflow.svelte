<script lang="ts">
  // Überlauf-Panel der Tray-Icons: alle Icons, die in Windows nicht angeheftet sind.
  // Liegt über dem Pfeil „^“ im Dock; ein Klick auf ein Icon schließt es (wie bei Windows).
  import { cubicOut } from "svelte/easing";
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

  function extend(_node: Element, { duration = 200 } = {}) {
    return {
      duration,
      easing: cubicOut,
      css: (t: number) => `opacity: ${Math.min(1, t * 1.6)}; transform: translateY(${(1 - t) * 16}px) scale(${0.94 + 0.06 * t});`,
    };
  }
</script>

<div
  class="overflow"
  bind:this={element}
  style:left="{left}px"
  style:grid-template-columns="repeat({Math.min(items.length, COLUMNS)}, {CELL}px)"
  in:extend|global
  out:extend|global={{ duration: 140 }}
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
    border-radius: 14px;
    background: rgba(18, 18, 28, 0.92);
    /* Kein Außenschatten (die Fensterregion würde ihn abschneiden), siehe MiniPlayer. */
    box-shadow:
      inset 0 0 0 1px rgba(255, 255, 255, 0.16),
      inset 0 1px 0 rgba(255, 255, 255, 0.22);
    pointer-events: auto;
    transform-origin: bottom center;
  }
</style>
