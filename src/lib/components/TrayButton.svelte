<script lang="ts">
  // Ein Tray-Icon: Links-, Rechts- und Doppelklick gehen an das Programm.
  import type { TrayButton as Button, TrayState } from "../trayState.svelte";
  import type { TrayItem } from "../types";

  let { tray, item, size = 26, onclicked }: { tray: TrayState; item: TrayItem; size?: number; onclicked?: () => void } = $props();

  function send(button: Button) {
    tray.click(item, button);
    onclicked?.();
  }
</script>

<button
  type="button"
  style:width="{size}px"
  style:height="{size}px"
  title={item.tip}
  aria-label={item.tip || "Tray-Symbol"}
  onclick={() => send("left")}
  ondblclick={() => send("double")}
  oncontextmenu={(event) => {
    event.preventDefault();
    send("right");
  }}
>
  <img src={item.icon} alt="" draggable="false" />
</button>

<style>
  button {
    display: grid;
    place-items: center;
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
