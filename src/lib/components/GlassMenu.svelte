<script lang="ts">
  // Glas-Kontextmenü über einem Dock-Icon (Rechtsklick). Ersetzt das graue Windows-Menü.
  // Liegt im Dock-Fenster wie die anderen Panels: Klick außerhalb oder auf einen Eintrag schließt es.
  import { cubicOut } from "svelte/easing";
  import type { MenuEntry } from "../dockMenu";
  import type { DockItem } from "../types";

  interface Props {
    item: DockItem;
    icon: string | undefined;
    /** Mitte des Icons (x im Dock-Fenster). */
    anchorX: number;
    entries: MenuEntry[];
    element?: HTMLDivElement;
    onlayout: () => void;
    onclose: () => void;
  }
  let { item, icon, anchorX, entries, element = $bindable(), onlayout, onclose }: Props = $props();

  const WIDTH = 220;
  const left = $derived(Math.max(8, Math.min(window.innerWidth - WIDTH - 8, anchorX - WIDTH / 2)));

  function pick(entry: MenuEntry) {
    onclose();
    entry.run();
  }

  function extend(_node: Element, { duration = 180 } = {}) {
    return {
      duration,
      easing: cubicOut,
      css: (t: number) => `opacity: ${Math.min(1, t * 1.6)}; transform: translateY(${(1 - t) * 12}px) scale(${0.94 + 0.06 * t});`,
    };
  }
</script>

<div
  class="menu"
  role="menu"
  bind:this={element}
  style:left="{left}px"
  style:width="{WIDTH}px"
  in:extend|global
  out:extend|global={{ duration: 120 }}
  onintroend={onlayout}
>
  <div class="head">
    {#if icon}
      <img src={icon} alt="" draggable="false" />
    {:else}
      <span class="letter">{item.name.slice(0, 1)}</span>
    {/if}
    <span class="name">{item.name}</span>
  </div>
  {#each entries as entry, i (entry.label)}
    {#if entry.danger && i > 0}
      <div class="separator"></div>
    {/if}
    <button type="button" role="menuitem" class:danger={entry.danger} onclick={() => pick(entry)}>{entry.label}</button>
  {/each}
</div>

<style>
  .menu {
    position: fixed;
    bottom: 82px;
    display: flex;
    flex-direction: column;
    padding: 6px;
    box-sizing: border-box;
    border-radius: 14px;
    color: #fff;
    background: rgba(18, 18, 28, 0.92);
    /* Kein Außenschatten (die Fensterregion würde ihn abschneiden), siehe MiniPlayer. */
    box-shadow:
      inset 0 0 0 1px rgba(255, 255, 255, 0.16),
      inset 0 1px 0 rgba(255, 255, 255, 0.22);
    font-family: "Segoe UI Variable Text", "Segoe UI", sans-serif;
    font-size: 13px;
    pointer-events: auto;
    transform-origin: bottom center;
  }
  .head {
    display: flex;
    align-items: center;
    gap: 8px;
    padding: 6px 8px 8px;
    margin-bottom: 4px;
    border-bottom: 1px solid rgba(255, 255, 255, 0.1);
  }
  .head img,
  .letter {
    width: 20px;
    height: 20px;
    flex: none;
  }
  .letter {
    display: grid;
    place-items: center;
    border-radius: 5px;
    background: rgba(255, 255, 255, 0.15);
    font-weight: 600;
  }
  .name {
    overflow: hidden;
    font-weight: 600;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  button {
    padding: 7px 10px;
    border: 0;
    border-radius: 8px;
    color: inherit;
    font: inherit;
    text-align: left;
    background: transparent;
    cursor: default;
  }
  button:hover {
    background: rgba(255, 255, 255, 0.12);
  }
  .danger {
    color: #ff8a8a;
  }
  .danger:hover {
    background: rgba(255, 90, 90, 0.18);
  }
  .separator {
    height: 1px;
    margin: 4px 6px;
    background: rgba(255, 255, 255, 0.1);
  }
</style>
