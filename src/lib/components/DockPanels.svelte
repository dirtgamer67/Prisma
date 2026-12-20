<script lang="ts">
  // Die Panels über dem Dock-Balken (immer höchstens eins, siehe dockPanels.svelte.ts).
  import type { ControlState } from "../controlState.svelte";
  import type { DockPanels } from "../dockPanels.svelte";
  import type { NowPlaying } from "../nowPlaying.svelte";
  import type { TrayState } from "../trayState.svelte";
  import type { DockItem } from "../types";
  import type { SettingSwitch } from "../videoSwitch.svelte";
  import ControlCenter from "./ControlCenter.svelte";
  import type { MenuEntry } from "../dockMenu";
  import GlassMenu from "./GlassMenu.svelte";
  import MiniPlayer from "./MiniPlayer.svelte";
  import TrayOverflow from "./TrayOverflow.svelte";
  import TimerAlert from "./TimerAlert.svelte";
  import VolumeBubble from "./VolumeBubble.svelte";
  import PanelNeck from "./PanelNeck.svelte";
  import JarvisPanel from "./JarvisPanel.svelte";
  import type { Jarvis } from "../jarvisState.svelte";
  import type { TimerState } from "../timerState.svelte";

  interface Props {
    panels: DockPanels;
    control: ControlState;
    tray: TrayState;
    now: NowPlaying;
    musicMode: SettingSwitch;
    lyrics: SettingSwitch;
    /** Glas-Menü: Icon, für das es offen ist, samt Bild und Einträgen. */
    menu: { item: DockItem; icon: string | undefined; entries: MenuEntry[] } | null;
    timer: TimerState;
    jarvis: Jarvis;
    onlayout: () => void;
  }
  let { panels, control, tray, now, musicMode, lyrics, menu, timer, jarvis, onlayout }: Props = $props();
</script>

{#if panels.visible === "control"}
  <ControlCenter {control} {timer} request={panels.controlRequest} right={panels.controlRight} bind:element={panels.elements.control} {onlayout} />
{/if}

{#if panels.visible === "tray"}
  <TrayOverflow {tray} centerX={panels.trayCenter} bind:element={panels.elements.tray} {onlayout} onclose={() => panels.close("tray")} />
{/if}

{#if panels.visible === "menu" && menu}
  <GlassMenu
    item={menu.item}
    icon={menu.icon}
    anchorX={panels.menuAnchor}
    entries={menu.entries}
    bind:element={panels.elements.menu}
    {onlayout}
    onclose={() => panels.close("menu")}
  />
{/if}

{#if panels.visible === "volume" && control.master}
  <VolumeBubble master={control.master} right={panels.controlRight} bind:element={panels.elements.volume} {onlayout} />
{/if}

{#if panels.visible === "alarm"}
  <TimerAlert {timer} durationMs={panels.alarmMs} bind:element={panels.elements.alarm} {onlayout} onclose={() => panels.close("alarm")} />
{/if}

{#if panels.visible === "mini"}
  <MiniPlayer {now} {musicMode} {lyrics} bind:element={panels.elements.mini} {onlayout} onclose={() => panels.close("mini")} />
{/if}

{#if panels.visible === "jarvis"}
  <JarvisPanel {jarvis} centerX={panels.jarvisCenter} bind:element={panels.elements.jarvis} {onlayout} onclose={() => panels.close("jarvis")} />
{/if}

<PanelNeck {panels} />
