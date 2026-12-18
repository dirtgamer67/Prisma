<script lang="ts">
  // Die Panels über dem Dock-Balken (immer höchstens eins, siehe dockPanels.svelte.ts).
  import type { ControlState } from "../controlState.svelte";
  import type { DockPanels } from "../dockPanels.svelte";
  import type { NowPlaying } from "../nowPlaying.svelte";
  import type { TrayState } from "../trayState.svelte";
  import type { SettingSwitch } from "../videoSwitch.svelte";
  import ControlCenter from "./ControlCenter.svelte";
  import MiniPlayer from "./MiniPlayer.svelte";
  import TrayOverflow from "./TrayOverflow.svelte";

  interface Props {
    panels: DockPanels;
    control: ControlState;
    tray: TrayState;
    now: NowPlaying;
    musicMode: SettingSwitch;
    lyrics: SettingSwitch;
    onlayout: () => void;
  }
  let { panels, control, tray, now, musicMode, lyrics, onlayout }: Props = $props();
</script>

{#if panels.visible === "control"}
  <ControlCenter {control} right={panels.controlRight} bind:element={panels.elements.control} {onlayout} />
{/if}

{#if panels.visible === "tray"}
  <TrayOverflow {tray} centerX={panels.trayCenter} bind:element={panels.elements.tray} {onlayout} onclose={() => panels.close("tray")} />
{/if}

{#if panels.visible === "mini"}
  <MiniPlayer {now} {musicMode} {lyrics} bind:element={panels.elements.mini} {onlayout} onclose={() => panels.close("mini")} />
{/if}
