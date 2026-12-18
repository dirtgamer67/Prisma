<script lang="ts">
  // Tray-Icons (Infobereich) im Dock, links neben Netz/Lautstärke. Klicks gehen an das
  // jeweilige Programm – wie bei der Windows-Taskleiste (Links-, Rechts-, Doppelklick).
  import { onMount } from "svelte";
  import * as api from "../api";
  import type { TrayItem } from "../types";

  let items = $state<TrayItem[]>([]);

  onMount(() => {
    api.trayIcons().then((list) => (items = list)).catch((err) => api.reportError("Tray-Icons laden", err));
    const off = api.onTrayChanged((list) => (items = list));
    return () => void off.then((unlisten) => unlisten());
  });

  function click(item: TrayItem, button: "left" | "right" | "double") {
    api.trayClick(item.id, button).catch((err) => api.reportError("Tray-Klick", err));
  }
</script>

{#if items.length > 0}
  <div class="tray">
    {#each items as item (item.id)}
      <button
        type="button"
        title={item.tip}
        aria-label={item.tip || "Tray-Symbol"}
        onclick={() => click(item, "left")}
        ondblclick={() => click(item, "double")}
        oncontextmenu={(event) => {
          event.preventDefault();
          click(item, "right");
        }}
      >
        <img src={item.icon} alt="" draggable="false" />
      </button>
    {/each}
  </div>
{/if}

<style>
  .tray {
    display: flex;
    align-items: center;
    gap: 2px;
    margin-right: 4px;
  }
  button {
    display: grid;
    place-items: center;
    width: 26px;
    height: 26px;
    padding: 0;
    border: none;
    border-radius: 6px;
    background: transparent;
    cursor: default;
  }
  button:hover {
    background: rgba(255, 255, 255, 0.12);
  }
  img {
    width: 16px;
    height: 16px;
  }
</style>
