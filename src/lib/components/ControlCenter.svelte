<script lang="ts">
  // Kontrollzentrum über dem Dock (Klick auf Netz/Lautsprecher neben der Uhr):
  // WLAN und Bluetooth an/aus, Gesamtlautstärke und Lautstärke pro App.
  // Die App-Liste wird beim Öffnen frisch geladen (Windows meldet neue Ton-Sitzungen nicht von selbst).
  import { onMount, tick } from "svelte";
  import { cubicOut } from "svelte/easing";
  import * as api from "../api";
  import type { ControlState } from "../controlState.svelte";
  import { throttle, type Throttled } from "../throttle";
  import type { AppVolume } from "../types";
  import NetIcon from "./NetIcon.svelte";
  import SpeakerIcon from "./SpeakerIcon.svelte";
  import VolumeSlider from "./VolumeSlider.svelte";

  interface Props {
    control: ControlState;
    /** Abstand des Panels vom rechten Fensterrand (rechts bündig mit dem Dock). */
    right: number;
    element?: HTMLDivElement;
    onlayout: () => void;
  }
  let { control, right, element = $bindable(), onlayout }: Props = $props();

  let apps = $state<AppVolume[]>([]);
  let icons = $state<Record<string, string>>({});
  const senders = new Map<string, Throttled<number>>();

  onMount(() => {
    onlayout(); // Rust nimmt das Panel in den klickbaren Bereich auf …
    api
      .getAppVolumes()
      .then(async (list) => {
        apps = list;
        loadIcons(list);
        await tick();
        onlayout(); // … und nach dem Laden der Liste in voller Höhe
      })
      .catch((err) => api.reportError("App-Lautstärken lesen", err));
    return () => queueMicrotask(onlayout); // nach dem Schließen wieder heraus
  });

  function loadIcons(list: AppVolume[]) {
    for (const app of list) {
      if (!app.path || icons[app.path]) continue;
      const path = app.path;
      api
        .getIcon(path)
        .then((url) => (icons = { ...icons, [path]: url }))
        .catch(() => {}); // kein Icon → Anfangsbuchstabe (Fehler steht schon im Rust-Log)
    }
  }

  function setApp(app: AppVolume, change: { volume?: number; muted?: boolean }) {
    apps = apps.map((a) => (a.id === app.id ? { ...a, ...change } : a));
    api.setAppVolume(app.id, change).catch((err) => api.reportError("App-Lautstärke setzen", err));
  }

  function appVolume(app: AppVolume): Throttled<number> {
    let sender = senders.get(app.id);
    if (!sender) {
      sender = throttle((volume: number) => setApp(app, { volume, muted: false }), 40);
      senders.set(app.id, sender);
    }
    return sender;
  }

  const net = $derived(control.network);
  const netTitle = $derived(
    !net || net.kind === "none" ? "Nicht verbunden" : net.kind === "wlan" ? (net.name ?? "WLAN") : net.kind === "ethernet" ? "Ethernet" : "Mobilfunk",
  );
  const netDetail = $derived(!net || net.kind === "none" ? "" : net.internet ? "Verbunden" : "Kein Internet");

  /** Aus dem Dock heraus nach oben ausfahren. */
  function extend(_node: Element, { duration = 220 } = {}) {
    return {
      duration,
      easing: cubicOut,
      css: (t: number) => `opacity: ${Math.min(1, t * 1.6)}; transform: translateY(${(1 - t) * 30}px) scale(${0.95 + 0.05 * t});`,
    };
  }
</script>

<div
  class="center"
  bind:this={element}
  style:right="{right}px"
  in:extend|global
  out:extend|global={{ duration: 160 }}
  onintroend={onlayout}
>
  <div class="tiles">
    <button
      class="tile"
      class:on={net?.wifiOn}
      disabled={net?.wifiOn == null}
      title={net?.wifiOn ? "WLAN ausschalten" : "WLAN einschalten"}
      onclick={() => net?.wifiOn != null && control.setRadio("wifi", !net.wifiOn)}
    >
      <NetIcon network={net} size={20} />
      <span class="tile-text"><b>{netTitle}</b><small>{netDetail || (net?.wifiOn ? "WLAN an" : "WLAN aus")}</small></span>
    </button>
    <button
      class="tile"
      class:on={net?.bluetoothOn}
      disabled={net?.bluetoothOn == null}
      title={net?.bluetoothOn ? "Bluetooth ausschalten" : "Bluetooth einschalten"}
      onclick={() => net?.bluetoothOn != null && control.setRadio("bluetooth", !net.bluetoothOn)}
    >
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
        <path d="M7 7l10 10-5 4V3l5 4L7 17" />
      </svg>
      <span class="tile-text"><b>Bluetooth</b><small>{net?.bluetoothOn == null ? "nicht vorhanden" : net.bluetoothOn ? "An" : "Aus"}</small></span>
    </button>
  </div>

  {#if control.master}
    {@const master = control.master}
    <div class="row master">
      <button class="mute" title={master.muted ? "Ton an" : "Ton aus"} onclick={() => control.setMaster({ muted: !master.muted })}>
        <SpeakerIcon volume={master.volume} muted={master.muted} />
      </button>
      <VolumeSlider value={master.volume} label="Gesamtlautstärke" onchange={(volume) => control.setMaster({ volume, muted: false })} />
      <span class="percent">{Math.round(master.volume * 100)}</span>
    </div>
  {/if}

  {#if apps.length > 0}
    <h3>Apps</h3>
    <ul class="apps">
      {#each apps as app (app.id)}
        <li class="row">
          <button class="mute app-icon" title={app.muted ? `${app.name}: Ton an` : `${app.name}: Ton aus`} onclick={() => setApp(app, { muted: !app.muted })}>
            {#if app.path && icons[app.path]}
              <img src={icons[app.path]} alt="" />
            {:else}
              <span class="letter">{app.name.slice(0, 1)}</span>
            {/if}
            {#if app.muted}<span class="muted-badge">×</span>{/if}
          </button>
          <span class="name" title={app.name}>{app.name}</span>
          <VolumeSlider value={app.volume} label="Lautstärke {app.name}" onchange={(v) => appVolume(app)(v)} />
          <span class="percent">{Math.round(app.volume * 100)}</span>
        </li>
      {/each}
    </ul>
  {/if}

  <div class="links">
    <button onclick={() => api.openSettings("sound").catch((err) => api.reportError("Einstellungen öffnen", err))}>Sound-Einstellungen</button>
    <button onclick={() => api.openSettings("network").catch((err) => api.reportError("Einstellungen öffnen", err))}>Netzwerk</button>
  </div>
</div>

<style>
  .center {
    position: fixed;
    bottom: 82px;
    display: flex;
    flex-direction: column;
    gap: 10px;
    width: 360px;
    max-height: 326px;
    padding: 12px;
    box-sizing: border-box;
    border-radius: 18px;
    color: #fff;
    background: rgba(18, 18, 28, 0.92);
    /* Kein Außenschatten (die Fensterregion würde ihn abschneiden), siehe MiniPlayer. */
    box-shadow:
      inset 0 0 0 1px rgba(255, 255, 255, 0.16),
      inset 0 1px 0 rgba(255, 255, 255, 0.22);
    font-family: "Segoe UI Variable Text", "Segoe UI", sans-serif;
    font-size: 13px;
    pointer-events: auto;
    transform-origin: bottom right;
  }
  button {
    border: 0;
    color: inherit;
    font: inherit;
    background: transparent;
    cursor: default;
  }
  .tiles {
    display: grid;
    grid-template-columns: 1fr 1fr;
    gap: 8px;
  }
  .tile {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px;
    border-radius: 12px;
    text-align: left;
    background: rgba(255, 255, 255, 0.08);
    transition: background 0.15s ease;
  }
  .tile:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.14);
  }
  .tile.on {
    background: color-mix(in srgb, #6cb4ff 55%, rgba(255, 255, 255, 0.1));
  }
  .tile:disabled {
    opacity: 0.45;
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
  .row {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .mute {
    position: relative;
    display: grid;
    place-items: center;
    flex: none;
    width: 30px;
    height: 30px;
    border-radius: 8px;
  }
  .mute:hover {
    background: rgba(255, 255, 255, 0.12);
  }
  .percent {
    flex: none;
    width: 28px;
    text-align: right;
    font-variant-numeric: tabular-nums;
    opacity: 0.8;
  }
  h3 {
    margin: 2px 0 -4px;
    font-size: 12px;
    font-weight: 600;
    opacity: 0.6;
  }
  .apps {
    display: flex;
    flex-direction: column;
    gap: 4px;
    margin: 0;
    padding: 0;
    padding-right: 6px; /* Platz für die Scrollleiste */
    overflow-y: auto;
    list-style: none;
    scrollbar-width: thin;
  }
  .app-icon img {
    width: 22px;
    height: 22px;
  }
  .letter {
    display: grid;
    place-items: center;
    width: 22px;
    height: 22px;
    border-radius: 6px;
    background: rgba(255, 255, 255, 0.16);
    font-weight: 600;
  }
  .muted-badge {
    position: absolute;
    right: 1px;
    bottom: 1px;
    width: 12px;
    height: 12px;
    border-radius: 50%;
    background: #e5484d;
    font-size: 10px;
    line-height: 12px;
  }
  .name {
    flex: none;
    width: 92px;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .links {
    display: flex;
    justify-content: flex-end;
    gap: 6px;
  }
  .links button {
    padding: 4px 8px;
    border-radius: 6px;
    font-size: 12px;
    opacity: 0.7;
  }
  .links button:hover {
    opacity: 1;
    background: rgba(255, 255, 255, 0.1);
  }
</style>
