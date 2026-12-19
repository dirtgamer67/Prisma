<script lang="ts">
  // Kontrollzentrum über dem Dock (Klick auf Netz/Lautsprecher neben der Uhr):
  // WLAN und Bluetooth an/aus, Gesamtlautstärke und Lautstärke pro App.
  // Die App-Liste wird beim Öffnen frisch geladen (Windows meldet neue Ton-Sitzungen nicht von selbst).
  import { liquidLight } from "../liquidLight";
  import { onMount, tick } from "svelte";
  import { bubble } from "../bubble";
  import * as api from "../api";
  import type { ControlState } from "../controlState.svelte";
  import { throttle, type Throttled } from "../throttle";
  import type { AppVolume } from "../types";
  import BluetoothList from "./BluetoothList.svelte";
  import CalendarView from "./CalendarView.svelte";
  import TimerView from "./TimerView.svelte";
  import ToolTiles from "./ToolTiles.svelte";
  import type { TimerState } from "../timerState.svelte";
  import RadioTiles from "./RadioTiles.svelte";
  import WifiList from "./WifiList.svelte";
  import SpeakerIcon from "./SpeakerIcon.svelte";
  import VolumeSlider from "./VolumeSlider.svelte";

  interface Props {
    control: ControlState;
    timer: TimerState;
    /** Gewünschte Ansicht (Klick auf Uhr/Timer-Pille), siehe dockPanels.svelte.ts. */
    request: { view: "calendar" | "timer" | null; n: number };
    /** Abstand des Panels vom rechten Fensterrand (rechts bündig mit dem Dock). */
    right: number;
    element?: HTMLDivElement;
    onlayout: () => void;
  }
  let { control, timer, request, right, element = $bindable(), onlayout }: Props = $props();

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

  // Statt der Lautstärke: WLAN-Netze, Bluetooth-Geräte, Kalender oder Timer (Pfeil an der Kachel).
  type View = "wifi" | "bluetooth" | "calendar" | "timer";
  let view = $state<View | null>(null);
  const toggleView = (next: View) => (view = view === next ? null : next);
  $effect(() => {
    view = request.view; // bei jeder neuen Bitte (n zählt hoch)
  });

  // Höhe ändert sich (Liste geladen, Ansicht gewechselt) → Rust muss den klickbaren Bereich anpassen.
  $effect(() => {
    if (!element) return;
    const observer = new ResizeObserver(() => onlayout());
    observer.observe(element);
    return () => observer.disconnect();
  });

</script>

<div
  class="center lg"
  use:liquidLight
  bind:this={element}
  style:right="{right}px"
  in:bubble|global
  out:bubble|global={{ leave: true }}
  onintroend={onlayout}
>
  <RadioTiles {control} view={view === "wifi" || view === "bluetooth" ? view : null} onview={toggleView} />
  <ToolTiles {timer} {view} onview={toggleView} />

  {#if view === "calendar"}
    <CalendarView />
  {:else if view === "timer"}
    <TimerView {timer} />
  {:else if view === "wifi"}
    <WifiList wifiOn={control.network?.wifiOn ?? null} />
  {:else if view === "bluetooth"}
    <BluetoothList bluetoothOn={control.network?.bluetoothOn ?? null} />
  {:else}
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

  {/if}

  {#if view !== "calendar" && view !== "timer"}
  <div class="links">
    <button onclick={() => api.openSettings("sound").catch((err) => api.reportError("Einstellungen öffnen", err))}>Sound-Einstellungen</button>
    <button onclick={() => api.openSettings("network").catch((err) => api.reportError("Einstellungen öffnen", err))}>Netzwerk</button>
  </div>
  {/if}
</div>

<style>
  .center {
    position: fixed;
    bottom: 82px;
    display: flex;
    flex-direction: column;
    gap: 10px;
    width: 360px;
    max-height: 392px; /* Dock-Fenster 480 px hoch (dock_window.rs) */
    padding: 12px;
    box-sizing: border-box;
    color: #fff;
    /* Glas: Klasse „lg“ (styles/material.css), Unschärfe dahinter: panel_glass.rs.
       Kein Außenschatten (die Fensterregion würde ihn abschneiden). */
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
