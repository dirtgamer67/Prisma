<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../api";
  import { showItemMenu } from "../contextMenu";
  import { buildDockItems, normalizePath } from "../dockItems";
  import { createDockMotion, type MotionFrame } from "../dockMotion";
  import { DEFAULT_MAGNIFY, magnify, withStrength, type IconTransform } from "../magnify";
  import { createNowPlaying } from "../nowPlaying.svelte";
  import { createPreviewHover, DEFAULT_PREVIEW_DELAYS } from "../previewHover";
  import { createLyricsSwitch, createVideoSwitch } from "../videoSwitch.svelte";
  import type { BarRect, DockItem, PinnedApp, RunningState } from "../types";
  import Clock from "./Clock.svelte";
  import ControlCenter from "./ControlCenter.svelte";
  import StatusIcons from "./StatusIcons.svelte";
  import TrayIcons from "./TrayIcons.svelte";
  import TrayOverflow from "./TrayOverflow.svelte";
  import { createTrayState } from "../trayState.svelte";
  import { createControlState } from "../controlState.svelte";
  import MediaWidget from "./MediaWidget.svelte";
  import DockIcon from "./DockIcon.svelte";
  import MiniPlayer from "./MiniPlayer.svelte";
  import PreviewPanel from "./PreviewPanel.svelte";
  import StartButton from "./StartButton.svelte";
  import SearchButton from "./SearchButton.svelte";

  /** So lange bleibt der klickbare Bereich nach dem Verlassen groß (Icons schrumpfen noch). */
  const SHRINK_DELAY_MS = 220;

  let pinned = $state<PinnedApp[]>([]);
  let running = $state<RunningState>({ apps: [], activePath: null });
  let icons = $state<Record<string, string>>({});
  let launching = $state<Record<string, boolean>>({});
  /** Was gerade gezeichnet wird – kommt aus dem Takt (dockMotion), erst nachdem das Glas folgt. */
  let motionFrame = $state<MotionFrame>({ pointerX: null, strength: 0 });
  let expanded = false;
  let pointerInBar = false;
  let bar: HTMLDivElement;
  let previewElement = $state<HTMLDivElement>();
  let iconElements = $state<HTMLButtonElement[]>([]);

  const groups = $derived(buildDockItems(pinned, running));
  const items = $derived([...groups.pinned, ...groups.others]);

  /**
   * Vergrößerung für einen Zustand. Icon-Mitten in Fenster-Koordinaten (ohne Vergrößerung;
   * offsetLeft ignoriert transform) – die ändern sich nicht, wenn die Leiste wächst.
   */
  function transformsFor(frame: MotionFrame): IconTransform[] {
    const left = bar?.getBoundingClientRect().left ?? 0;
    const centers = items.map((_, i) => {
      const el = iconElements[i];
      return el ? left + el.offsetLeft + el.offsetWidth / 2 : 0;
    });
    return withStrength(magnify(centers, frame.pointerX, DEFAULT_MAGNIFY), frame.strength);
  }
  const transforms: IconTransform[] = $derived(transformsFor(motionFrame));

  // Zusätzliche Breite eines vergrößerten Icons.
  const extraOf = (t: IconTransform) => DEFAULT_MAGNIFY.baseSize * (t.scale - 1);
  // Um so viel wächst die Icon-Reihe nach links und rechts → Balken wächst mit, Uhr rückt nach rechts.
  function spreadOf(list: IconTransform[]): number {
    const last = list.at(-1);
    return last ? Math.round(last.shift + extraOf(last) / 2) : 0;
  }
  const spread = $derived(spreadOf(transforms));
  // Der Trennstrich zwischen angepinnten und anderen Apps rückt mit.
  const groupDividerShift = $derived.by(() => {
    const first = transforms[groups.pinned.length];
    return first ? first.shift - extraOf(first) / 2 : 0;
  });

  // --- Fenster-Vorschau ---
  let previewPath = $state<string | null>(null);
  const hover = createPreviewHover({
    ...DEFAULT_PREVIEW_DELAYS,
    onChange: (path) => {
      previewPath = path;
      updateExpanded();
      if (path === null) sendLayout();
    },
  });
  const previewIndex = $derived(items.findIndex((i) => normalizePath(i.path) === previewPath && i.windows.length > 0));
  const previewItem = $derived(previewIndex >= 0 ? items[previewIndex] : null);
  // Mitte des Icons ohne Vergrößerung – darüber steht die Vorschau.
  const previewAnchor = $derived.by(() => {
    const el = iconElements[previewIndex];
    return el && bar ? bar.getBoundingClientRect().left + el.offsetLeft + el.offsetWidth / 2 : 0;
  });

  // --- Musik + Mini-Player ---
  // Klick auf den Titel im Widget fährt den Mini-Player aus bzw. wieder ein
  // (unabhängig vom Musik-Modus). Während einer Fenster-Vorschau ist er kurz weg.
  const now = createNowPlaying();
  const musicMode = createVideoSwitch();
  const lyrics = createLyricsSwitch();
  // Kontrollzentrum (Etappe 5) – nie zusammen mit dem Mini-Player offen.
  const control = createControlState();
  let controlOpen = $state(false);
  let controlElement = $state<HTMLDivElement>();
  let controlRight = $state(12);
  const showControl = $derived(controlOpen && !previewItem);
  function toggleControl() {
    if (!controlOpen && bar) controlRight = Math.max(8, window.innerWidth - bar.getBoundingClientRect().right);
    controlOpen = !controlOpen;
    if (controlOpen) {
      miniOpen = false;
      trayOpen = false;
    }
  }

  // Tray-Überlauf „^“ – immer nur ein Panel über dem Balken.
  const tray = createTrayState();
  onMount(() => () => tray.destroy());
  let trayOpen = $state(false);
  let trayElement = $state<HTMLDivElement>();
  let trayCenter = $state(0);
  const showTray = $derived(trayOpen && !previewItem);
  function toggleTray(centerX: number) {
    trayCenter = centerX;
    trayOpen = !trayOpen;
    if (trayOpen) {
      controlOpen = false;
      miniOpen = false;
    }
  }

  // Klick außerhalb des Docks schließt Kontrollzentrum und Mini-Player (Maus-Haken läuft nur, solange einer offen ist).
  $effect(() => {
    if (!showControl && !showMini && !showTray) return;
    api.watchOutsideClicks(true).catch((err) => api.reportError("Klick-Wächter an", err));
    const stop = api.onOutsideClick(() => {
      controlOpen = false;
      miniOpen = false;
      trayOpen = false;
    });
    return () => {
      stop.then((unlisten) => unlisten()).catch((err) => api.reportError("Klick-Wächter abmelden", err));
      api.watchOutsideClicks(false).catch((err) => api.reportError("Klick-Wächter aus", err));
    };
  });

  let miniOpen = $state(false);
  let miniElement = $state<HTMLDivElement>();
  const showMini = $derived(now.media !== null && miniOpen && !previewItem);
  // Musik ganz aus → eingefahren lassen, bis wieder jemand klickt.
  $effect(() => {
    if (!now.media) miniOpen = false;
  });

  // Fehlende Icons nachladen (jedes nur einmal).
  const requested = new Set<string>();
  $effect(() => {
    for (const item of items) {
      const key = normalizePath(item.path);
      if (requested.has(key)) continue;
      requested.add(key);
      api
        .getIcon(item.path)
        .then((url) => (icons[key] = url))
        .catch((err) => console.warn(`Kein Icon für ${item.name}`, err)); // Rust hat es schon geloggt
    }
  });

  // --- Fensterregion: nur der Balken ist klickbar, beim Hovern das ganze Dock ---
  function sendLayout() {
    if (!bar) return;
    const rect = bar.getBoundingClientRect();
    api
      .setDockLayout({ x: rect.left, y: rect.top, width: rect.width, height: rect.height }, expanded, panelRects())
      .catch((err) => api.reportError("Dock-Layout", err));
  }

  /** Offene Panels über dem Balken, die klickbar sein müssen (Vorschau, Mini-Player). */
  function panelRects(): BarRect[] {
    const open = [
      previewItem ? previewElement : undefined,
      // Mini-Player zählt, solange er im DOM ist – auch beim Einfahren, sonst würde er abgeschnitten.
      miniElement,
    ];
    const rects = open
      // bind:this setzt beim Ausblenden null – solche Panels gibt es nicht mehr.
      .filter((el): el is HTMLDivElement => el != null)
      .map((el) => el.getBoundingClientRect())
      .map((r) => ({ x: r.left, y: r.top, width: r.width, height: r.height }));
    // Kontrollzentrum: Endgröße ohne die Ausfahr-Bewegung (offset* ignoriert transform) –
    // sonst bekommt Rust beim Öffnen das kleinere, verschobene Rechteck und schneidet den Rand ab.
    // Kontrollzentrum und Tray-Überlauf: Endgröße ohne die Ausfahr-Bewegung (offset* ignoriert transform).
    for (const el of [controlElement, trayElement]) {
      if (el) rects.push({ x: el.offsetLeft, y: el.offsetTop, width: el.offsetWidth, height: el.offsetHeight });
    }
    return rects;
  }

  let shrinkTimer: ReturnType<typeof setTimeout> | undefined;
  function setExpanded(value: boolean) {
    clearTimeout(shrinkTimer);
    if (value === expanded) return;
    if (value) {
      expanded = true;
      sendLayout();
    } else {
      shrinkTimer = setTimeout(() => {
        expanded = false;
        sendLayout();
      }, SHRINK_DELAY_MS);
    }
  }

  // Groß bleiben, solange die Maus auf dem Balken ist oder eine Vorschau offen ist.
  function updateExpanded() {
    setExpanded(pointerInBar || previewPath !== null);
  }

  // --- Maus: Takt, der erst das Glas verschiebt und dann zeichnet (siehe dockMotion.ts) ---
  const motion = createDockMotion({
    durationMs: 110,
    sync: (frame) => {
      if (!bar) return Promise.resolve();
      // Leistengröße NACH diesem Schritt vorhersagen: wächst um `next - spread` je Seite.
      const next = spreadOf(transformsFor(frame));
      const r = bar.getBoundingClientRect();
      const predicted = { x: r.left - (next - spread), y: r.top, width: r.width + 2 * (next - spread), height: r.height };
      return api
        .setDockLayout(predicted, expanded, panelRects())
        .catch((err) => api.reportError("Dock-Layout", err));
    },
    apply: (frame) => (motionFrame = frame),
  });

  function onPointerMove(event: PointerEvent) {
    motion.move(event.clientX);
  }
  function onPointerEnter(event: PointerEvent) {
    pointerInBar = true;
    updateExpanded();
    motion.move(event.clientX);
  }
  function onPointerLeave() {
    pointerInBar = false;
    updateExpanded();
    motion.leave();
  }

  /** Spielmodus an/aus: Maus ist woanders → Vergrößerung und Vorschau sofort zurücksetzen. */
  function resetHover() {
    hover.close();
    pointerInBar = false;
    updateExpanded();
    motion.reset();
  }

  // --- Aktionen ---
  async function activate(item: DockItem) {
    hover.close();
    const key = normalizePath(item.path);
    if (!item.running) {
      launching[key] = true;
      setTimeout(() => (launching[key] = false), 1200);
    }
    try {
      await api.activateApp(item.path);
    } catch (err) {
      launching[key] = false;
      api.reportError(`${item.name} öffnen`, err);
    }
  }

  function openMenu(item: DockItem) {
    hover.close();
    showItemMenu(item, {
      togglePin: () => {
        const action = item.pinned ? api.unpinApp(item.path) : api.pinApp(item.path);
        action.then((list) => (pinned = list)).catch((err) => api.reportError("Anheften/Lösen", err));
      },
      quit: () => {
        api.quitApp(item.path).catch((err) => api.reportError(`${item.name} beenden`, err));
      },
    }).catch((err) => api.reportError("Kontextmenü", err));
  }

  onMount(() => {
    let unlisten: (() => void) | undefined;
    let disposed = false;

    let unlistenReset: (() => void) | undefined;
    api
      .onRunningAppsChanged((state) => (running = state))
      .then((fn) => (disposed ? fn() : (unlisten = fn)))
      .catch((err) => api.reportError("Ereignis abonnieren", err));
    api
      .onDockReset(resetHover)
      .then((fn) => (disposed ? fn() : (unlistenReset = fn)))
      .catch((err) => api.reportError("Ereignis abonnieren", err));

    api
      .getDockState()
      .then((state) => {
        pinned = state.pinned;
        running = state.running;
      })
      .catch((err) => api.reportError("Dock-Zustand laden", err));

    // Balkengröße ändert sich, wenn Apps dazukommen oder gehen → Glas mitziehen.
    const observer = new ResizeObserver(sendLayout);
    observer.observe(bar);
    window.addEventListener("resize", sendLayout);

    return () => {
      disposed = true;
      unlisten?.();
      unlistenReset?.();
      observer.disconnect();
      window.removeEventListener("resize", sendLayout);
      clearTimeout(shrinkTimer);
    };
  });
</script>

{#if previewItem}
  <PreviewPanel
    item={previewItem}
    icon={icons[normalizePath(previewItem.path)]}
    anchorX={previewAnchor}
    bind:element={previewElement}
    onlayout={sendLayout}
    onfocus={(hwnd) => {
      hover.close();
      api.focusWindow(hwnd).catch((err) => api.reportError("Fenster fokussieren", err));
    }}
    onclosewindow={(hwnd) => api.closeWindow(hwnd).catch((err) => api.reportError("Fenster schließen", err))}
    onpointerenter={hover.panelEnter}
    onpointerleave={hover.panelLeave}
  />
{/if}

{#if showControl}
  <ControlCenter {control} right={controlRight} bind:element={controlElement} onlayout={sendLayout} />
{/if}

{#if showTray}
  <TrayOverflow {tray} centerX={trayCenter} bind:element={trayElement} onlayout={sendLayout} onclose={() => (trayOpen = false)} />
{/if}

{#if showMini}
  <MiniPlayer
    {now}
    {musicMode}
    {lyrics}
    bind:element={miniElement}
    onlayout={sendLayout}
    onclose={() => (miniOpen = false)}
  />
{/if}

<div class="dock">
  <div
    class="bar"
    role="toolbar"
    tabindex="-1"
    aria-label="Dock"
    bind:this={bar}
    style:--spread="{spread}px"
    onpointerenter={onPointerEnter}
    onpointermove={onPointerMove}
    onpointerleave={onPointerLeave}
  >
    <span class="leading" style:transform="translateX({-spread}px)">
      <StartButton />
      <SearchButton />
      <span class="divider"></span>
    </span>
    {#each items as item, i (normalizePath(item.path))}
      {#if i === groups.pinned.length && groups.others.length > 0 && groups.pinned.length > 0}
        <span class="divider" style:transform="translateX({groupDividerShift}px)"></span>
      {/if}
      <DockIcon
        {item}
        icon={icons[normalizePath(item.path)]}
        scale={transforms[i]?.scale ?? 1}
        shift={transforms[i]?.shift ?? 0}
        launching={launching[normalizePath(item.path)] ?? false}
        bind:element={iconElements[i]}
        onactivate={() => activate(item)}
        onmenu={() => openMenu(item)}
        onhover={(inside) =>
          inside ? hover.iconEnter(normalizePath(item.path), item.running && item.windows.length > 0) : hover.iconLeave()}
      />
    {/each}
    <span class="trailing" style:transform="translateX({spread}px)">
      <span class="divider"></span>
      <MediaWidget {now} {miniOpen} showLyrics={lyrics.enabled} ontoggleplayer={() => {
          miniOpen = !miniOpen;
          if (miniOpen) {
            controlOpen = false;
            trayOpen = false;
          }
        }} />
      <TrayIcons {tray} open={trayOpen} ontoggle={toggleTray} />
      <StatusIcons {control} open={controlOpen} ontoggle={toggleControl} />
      <Clock />
    </span>
  </div>
</div>

<style>
  .dock {
    position: fixed;
    left: 0;
    right: 0;
    bottom: 6px;
    display: flex;
    justify-content: center;
    pointer-events: none;
  }
  .bar {
    position: relative; /* Bezugspunkt für offsetLeft der Icons */
    pointer-events: auto;
    display: flex;
    align-items: flex-end;
    gap: var(--icon-gap);
    height: var(--bar-height);
    padding: 0 calc(12px + var(--spread, 0px));
    box-sizing: border-box;
    border-radius: var(--bar-radius);
    /* Das Glas selbst liefert das Acrylic-Fenster dahinter; hier nur Rand und Glanz. */
    background: var(--glass-sheen);
    box-shadow:
      inset 0 0 0 1px var(--glass-edge),
      inset 0 1px 0 rgba(255, 255, 255, 0.3);
    outline: none;
  }
  .leading,
  .trailing {
    display: flex;
    align-items: center;
    height: 100%;
  }
  .divider {
    align-self: center;
    width: 1px;
    height: 36px;
    margin: 0 4px;
    background: rgba(255, 255, 255, 0.25);
  }
</style>
