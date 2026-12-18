<script lang="ts">
  // WLAN-Netze in der Nähe: suchen, verbinden, trennen. Ein Passwort kann man im Dock nicht
  // eintippen (es nimmt nie den Tastatur-Fokus) – dafür öffnet sich die WLAN-Liste von Windows.
  import { onMount } from "svelte";
  import * as api from "../api";
  import type { WifiNetwork } from "../types";

  let { wifiOn }: { wifiOn: boolean | null } = $props();

  let networks = $state<WifiNetwork[]>([]);
  let status = $state<"loading" | "ready" | "location" | "error">("loading");
  let busy = $state<string | null>(null);
  let needsPassword = $state(false);
  let message = $state("");

  async function scan() {
    status = "loading";
    try {
      networks = await api.wifiScan();
      status = "ready";
    } catch (err) {
      status = String(err) === "location" ? "location" : "error";
      if (status === "error") api.reportError("WLAN-Suche", err);
    }
  }
  onMount(() => {
    if (wifiOn) scan();
  });

  async function connect(network: WifiNetwork) {
    busy = network.ssid;
    message = "";
    needsPassword = false;
    try {
      const outcome = await api.wifiConnect(network.ssid);
      if (outcome === "needsPassword") {
        needsPassword = true;
        message = `„${network.ssid}“ braucht ein Passwort.`;
      } else if (outcome === "failed") {
        message = `Verbinden mit „${network.ssid}“ fehlgeschlagen`;
      } else {
        await scan();
      }
    } catch (err) {
      api.reportError("WLAN verbinden", err);
      message = "Verbinden fehlgeschlagen";
    } finally {
      busy = null;
    }
  }

  async function disconnect() {
    try {
      await api.wifiDisconnect();
      await scan();
    } catch (err) {
      api.reportError("WLAN trennen", err);
    }
  }

  function choose(network: WifiNetwork) {
    if (network.connected || busy) return;
    // Erst ohne Passwort (bekanntes Netz) – Windows sagt, ob eins fehlt.
    connect(network);
  }
</script>

<div class="list">
  <div class="head">
    <b>WLAN</b>
    <button class="small" onclick={scan} disabled={status === "loading" || !wifiOn}>Neu suchen</button>
  </div>
  {#if !wifiOn}
    <p>WLAN ist aus.</p>
  {:else if status === "loading"}
    <p>Suche Netze …</p>
  {:else if status === "location"}
    <p>Windows zeigt Netze in der Nähe nur, wenn Desktop-Apps den Standort verwenden dürfen.</p>
    <button class="small" onclick={() => api.openSettings("location").catch((err) => api.reportError("Einstellungen öffnen", err))}>Standort-Einstellungen</button>
  {:else if status === "error"}
    <p>Suche fehlgeschlagen.</p>
  {:else if networks.length === 0}
    <p>Keine Netze gefunden.</p>
  {:else}
    <ul>
      {#each networks as network (network.ssid)}
        <li>
          <button class="item" class:connected={network.connected} onclick={() => choose(network)} disabled={busy !== null && busy !== network.ssid}>
            <span class="bars" title="Signal {network.signal}/4">
              {#each [1, 2, 3, 4] as bar (bar)}<i class:lit={network.signal >= bar} style:height="{bar * 3 + 2}px"></i>{/each}
            </span>
            <span class="name">{network.ssid}</span>
            {#if network.secured}<span class="lock" title="Gesichert">🔒</span>{/if}
            <small>{busy === network.ssid ? "Verbinde …" : network.connected ? "Verbunden" : ""}</small>
          </button>
          {#if network.connected}
            <button class="small" onclick={disconnect}>Trennen</button>
          {/if}
        </li>
      {/each}
    </ul>
  {/if}
  {#if message}<p class="message">{message}</p>{/if}
  {#if needsPassword}
    <button class="small" onclick={() => api.openSettings("networks").catch((err) => api.reportError("WLAN-Liste öffnen", err))}>
      Passwort in Windows eingeben
    </button>
  {/if}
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
    max-height: 200px;
    overflow-y: auto;
    list-style: none;
    scrollbar-width: thin;
  }
  li {
    display: flex;
    align-items: center;
    gap: 6px;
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
    flex: 1;
    align-items: center;
    gap: 10px;
    min-width: 0;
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
  .lock {
    font-size: 11px;
    opacity: 0.7;
  }
  small {
    opacity: 0.7;
  }
  .bars {
    display: flex;
    align-items: flex-end;
    gap: 2px;
    height: 14px;
  }
  .bars i {
    width: 3px;
    border-radius: 1px;
    background: rgba(255, 255, 255, 0.25);
  }
  .bars i.lit {
    background: #fff;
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
</style>
