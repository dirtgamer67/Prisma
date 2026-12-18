<script lang="ts">
  // Bluetooth-Geräte: gekoppelte (mit „Verbunden“) und Geräte in der Nähe zum Koppeln.
  import { onMount } from "svelte";
  import * as api from "../api";
  import type { BtDevice } from "../types";

  let { bluetoothOn }: { bluetoothOn: boolean | null } = $props();

  let devices = $state<BtDevice[]>([]);
  let status = $state<"loading" | "ready" | "error">("loading");
  let busy = $state<string | null>(null);
  let message = $state("");

  const paired = $derived(devices.filter((d) => d.paired));
  const nearby = $derived(devices.filter((d) => !d.paired));

  async function load() {
    status = "loading";
    try {
      devices = await api.bluetoothDevices();
      status = "ready";
    } catch (err) {
      api.reportError("Bluetooth-Geräte", err);
      status = "error";
    }
  }
  onMount(() => {
    if (bluetoothOn) load();
  });

  async function pair(device: BtDevice) {
    busy = device.id;
    message = "";
    try {
      if (await api.bluetoothPair(device.id)) await load();
      else message = `„${device.name}“ braucht eine Bestätigung – bitte in den Bluetooth-Einstellungen koppeln.`;
    } catch (err) {
      api.reportError("Bluetooth koppeln", err);
      message = "Koppeln fehlgeschlagen";
    } finally {
      busy = null;
    }
  }

  const openSettings = () => api.openSettings("bluetooth").catch((err) => api.reportError("Einstellungen öffnen", err));
</script>

<div class="list">
  <div class="head">
    <b>Bluetooth</b>
    <button class="small" onclick={load} disabled={status === "loading" || !bluetoothOn}>Neu suchen</button>
  </div>
  {#if !bluetoothOn}
    <p>Bluetooth ist aus.</p>
  {:else if status === "loading"}
    <p>Suche Geräte …</p>
  {:else if status === "error"}
    <p>Suche fehlgeschlagen.</p>
  {:else}
    <ul>
      {#if paired.length > 0}<li class="section">Gekoppelt</li>{/if}
      {#each paired as device (device.id)}
        <li>
          <button class="item" class:connected={device.connected} onclick={openSettings} title="In den Bluetooth-Einstellungen verbinden/trennen">
            <span class="name">{device.name}</span>
            <small>{device.connected ? "Verbunden" : "Nicht verbunden"}</small>
          </button>
        </li>
      {/each}
      <li class="section">In der Nähe</li>
      {#each nearby as device (device.id)}
        <li>
          <button class="item" onclick={() => pair(device)} disabled={busy !== null}>
            <span class="name">{device.name}</span>
            <small>{busy === device.id ? "Kopple …" : "Koppeln"}</small>
          </button>
        </li>
      {:else}
        <li><p>Nichts gefunden – Gerät in den Kopplungsmodus bringen und neu suchen.</p></li>
      {/each}
    </ul>
  {/if}
  {#if message}<p class="message">{message}</p>{/if}
  <button class="small link" onclick={openSettings}>Bluetooth-Einstellungen</button>
</div>

<style>
  .list {
    display: flex;
    flex-direction: column;
    gap: 6px;
    min-height: 0;
  }
  .head {
    display: flex;
    align-items: center;
    justify-content: space-between;
  }
  p {
    margin: 4px 2px;
    opacity: 0.75;
  }
  .message {
    color: #ffb4b4;
    opacity: 1;
  }
  ul {
    display: flex;
    flex-direction: column;
    gap: 2px;
    margin: 0;
    padding: 0 4px 0 0;
    max-height: 190px;
    overflow-y: auto;
    list-style: none;
    scrollbar-width: thin;
  }
  .section {
    margin: 4px 2px 0;
    font-size: 12px;
    font-weight: 600;
    opacity: 0.6;
  }
  button {
    border: 0;
    color: inherit;
    font: inherit;
    background: transparent;
    cursor: default;
  }
  .item {
    display: flex;
    align-items: center;
    gap: 10px;
    width: 100%;
    padding: 7px 8px;
    border-radius: 8px;
    text-align: left;
  }
  .item:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.1);
  }
  .item.connected {
    background: rgba(108, 180, 255, 0.22);
  }
  .item:disabled {
    opacity: 0.5;
  }
  .name {
    flex: 1;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  small {
    opacity: 0.7;
  }
  .small {
    padding: 4px 8px;
    border-radius: 6px;
    font-size: 12px;
    background: rgba(255, 255, 255, 0.1);
  }
  .small:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.18);
  }
  .small:disabled {
    opacity: 0.4;
  }
  .link {
    align-self: flex-end;
  }
</style>
