<script lang="ts">
  // WLAN- und Bluetooth-Kachel im Kontrollzentrum. Klick auf die Kachel = an/aus,
  // Klick auf den Pfeil = Liste der Netze/Geräte auf- bzw. (zweiter Klick) zuklappen.
  import type { ControlState } from "../controlState.svelte";
  import NetIcon from "./NetIcon.svelte";

  type View = "wifi" | "bluetooth" | null;
  let { control, view, onview }: { control: ControlState; view: View; onview: (view: "wifi" | "bluetooth") => void } = $props();

  const net = $derived(control.network);
  const netTitle = $derived(
    !net || net.kind === "none" ? "Nicht verbunden" : net.kind === "wlan" ? (net.name ?? "WLAN") : net.kind === "ethernet" ? "Ethernet" : "Mobilfunk",
  );
  const netDetail = $derived(!net || net.kind === "none" ? "" : net.internet ? "Verbunden" : "Kein Internet");
</script>

<div class="tiles">
  <div class="tile" class:on={net?.wifiOn} class:disabled={net?.wifiOn == null}>
    <button
      class="main"
      disabled={net?.wifiOn == null}
      title={net?.wifiOn ? "WLAN ausschalten" : "WLAN einschalten"}
      onclick={() => net?.wifiOn != null && control.setRadio("wifi", !net.wifiOn)}
    >
      <NetIcon network={net} size={20} />
      <span class="tile-text"><b>{netTitle}</b><small>{netDetail || (net?.wifiOn ? "WLAN an" : "WLAN aus")}</small></span>
    </button>
    <button class="more" class:open={view === "wifi"} disabled={net?.wifiOn == null} title="WLAN-Netze" aria-label="WLAN-Netze" onclick={() => onview("wifi")}>›</button>
  </div>
  <div class="tile" class:on={net?.bluetoothOn} class:disabled={net?.bluetoothOn == null}>
    <button
      class="main"
      disabled={net?.bluetoothOn == null}
      title={net?.bluetoothOn ? "Bluetooth ausschalten" : "Bluetooth einschalten"}
      onclick={() => net?.bluetoothOn != null && control.setRadio("bluetooth", !net.bluetoothOn)}
    >
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
        <path d="M7 7l10 10-5 4V3l5 4L7 17" />
      </svg>
      <span class="tile-text"><b>Bluetooth</b><small>{net?.bluetoothOn == null ? "nicht vorhanden" : net.bluetoothOn ? "An" : "Aus"}</small></span>
    </button>
    <button class="more" class:open={view === "bluetooth"} disabled={net?.bluetoothOn == null} title="Bluetooth-Geräte" aria-label="Bluetooth-Geräte" onclick={() => onview("bluetooth")}>›</button>
  </div>
</div>

<style>
  .tiles {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  .tile {
    display: flex;
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.08);
    overflow: hidden;
  }
  .tile.on {
    background: color-mix(in srgb, #6cb4ff 55%, rgba(255, 255, 255, 0.1));
  }
  .tile.disabled {
    opacity: 0.45;
  }
  button {
    border: 0;
    color: inherit;
    font: inherit;
    background: transparent;
    cursor: default;
    transition: background 0.15s ease;
  }
  button:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.1);
  }
  .main {
    display: flex;
    flex: 1;
    align-items: center;
    gap: 10px;
    min-width: 0;
    padding: 10px 6px 10px 10px;
    text-align: left;
  }
  .more {
    flex: none;
    width: 26px;
    border-left: 1px solid rgba(255, 255, 255, 0.12);
    font-size: 18px;
    transition: transform 0.15s ease, background 0.15s ease;
  }
  .more.open {
    background: rgba(255, 255, 255, 0.16);
  }
  .tile-text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .tile-text b,
  .tile-text small {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .tile-text small {
    opacity: 0.75;
  }
</style>
