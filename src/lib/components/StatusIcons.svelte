<script lang="ts">
  // Netz- und Lautstärke-Symbol im Dock (links neben der Uhr). Klick öffnet das
  // Kontrollzentrum, Mausrad ändert die Lautstärke in 2-%-Schritten.
  import type { ControlState } from "../controlState.svelte";
  import NetIcon from "./NetIcon.svelte";
  import SpeakerIcon from "./SpeakerIcon.svelte";

  interface Props {
    control: ControlState;
    open: boolean;
    ontoggle: () => void;
    /** Nach einer Änderung per Mausrad (Lautstärke-Blase zeigen). */
    onvolume?: () => void;
  }
  let { control, open, ontoggle, onvolume }: Props = $props();

  const percent = $derived(control.master ? Math.round(control.master.volume * 100) : null);
  const title = $derived(
    [
      control.network?.kind === "wlan" ? `WLAN: ${control.network.name ?? "verbunden"}` : null,
      control.network?.kind === "ethernet" ? "Ethernet" : null,
      control.network?.kind === "none" ? "Keine Verbindung" : null,
      control.network && control.network.kind !== "none" && !control.network.internet ? "Kein Internet" : null,
      percent === null ? null : control.master?.muted ? "Ton aus" : `Lautstärke ${percent} %`,
    ]
      .filter(Boolean)
      .join(" · "),
  );

  function onwheel(event: WheelEvent) {
    const master = control.master;
    if (!master) return;
    event.preventDefault();
    const step = event.deltaY < 0 ? 0.02 : -0.02;
    control.setMaster({ volume: Math.min(1, Math.max(0, master.volume + step)), muted: false });
    onvolume?.();
  }
</script>

<button class="status" class:open {title} aria-label="Kontrollzentrum" onclick={ontoggle} {onwheel}>
  <NetIcon network={control.network} />
  {#if control.master}
    <SpeakerIcon volume={control.master.volume} muted={control.master.muted} />
  {/if}
</button>

<style>
  .status {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 40px;
    margin: auto 2px;
    padding: 0 10px;
    border: 0;
    border-radius: 10px;
    color: var(--text);
    background: transparent;
    filter: drop-shadow(var(--text-shadow));
    cursor: default;
    transition: background 0.15s ease;
  }
  .status:hover,
  .status.open {
    background: rgba(255, 255, 255, 0.12);
  }
</style>
