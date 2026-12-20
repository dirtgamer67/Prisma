<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../api";
  import { menuEntries } from "../dockMenu";
  import { dockPulse } from "../dockPulse";
  import { buildDockItems, normalizePath } from "../dockItems";
  import { createDockMotion, type MotionFrame } from "../dockMotion";
  import { BUBBLE_FOLLOW_MS } from "../bubble";
  import { createGlassFollow } from "../glassFollow";
  import { neckScene } from "../neckScene";
  import { DEFAULT_MAGNIFY, magnify, withStrength, type IconTransform } from "../magnify";
  import { createNowPlaying } from "../nowPlaying.svelte";
  import { createPreviewHover, DEFAULT_PREVIEW_DELAYS } from "../previewHover";
  import { createLyricsSwitch, createVideoSwitch } from "../videoSwitch.svelte";
  import type { BarRect, DockItem, PinnedApp, RunningState } from "../types";
  import Clock from "./Clock.svelte";
  import StatusIcons from "./StatusIcons.svelte";
  import TimerPill from "./TimerPill.svelte";
  import { setMorphAnchor } from "../morph";
  import TrayIcons from "./TrayIcons.svelte";
  import DockPanels from "./DockPanels.svelte";
  import { createDockPanels } from "../dockPanels.svelte";
  import { createTrayState } from "../trayState.svelte";
  import { createControlState } from "../controlState.svelte";
  import { createTimerState } from "../timerState.svelte";
  import { playChime } from "../chime";
  import MediaWidget from "./MediaWidget.svelte";
  import DockIcon from "./DockIcon.svelte";
  import PreviewPanel from "./PreviewPanel.svelte";
  import StartButton from "./StartButton.svelte";
  import SearchButton from "./SearchButton.svelte";
  import JarvisButton from "./JarvisButton.svelte";
  import { createJarvis } from "../jarvisState.svelte";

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
  const control = createControlState();
  const tray = createTrayState();
  onMount(() => () => tray.destroy());
  const timer = createTimerState();
  onMount(() => {
    // Abgelaufen: Gong + Glas-Blase nur im Haupt-Dock (sonst klänge es pro Bildschirm einmal).
    const stop = api.isMainDock()
      ? api.onTimerDone((ms) => {
          playChime();
          panels.openAlarm(ms);
        })
      : null;
    return () => {
      timer.destroy();
      stop?.then((unlisten) => unlisten()).catch((err) => api.reportError("Timer-Ende abmelden", err));
    };
  });
  // Kontrollzentrum, Mini-Player, Tray-Überlauf – immer höchstens eins offen.
  const panels = createDockPanels({ blocked: () => previewItem !== null, hasMedia: () => now.media !== null });
  const jarvis = createJarvis(); // Sprachassistent: Kugel + Panel, nur wenn Jarvis installiert ist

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
  /** Für Ereignisse (ResizeObserver, onintroend …) – deren Argumente zählen nicht. */
  function sendLayout() {
    void layout(false);
  }

  function layout(animating: boolean): Promise<void> {
    if (!bar) return Promise.resolve();
    animating ||= glassFollow.active(); // Meldungen mitten in der Blase nicht auf volle Größe springen lassen
    const rect = bar.getBoundingClientRect();
    // Während einer Blasen-Animation folgt das Glas der sichtbaren Größe (glassFollow.ts).
    const glass = animating ? [...panels.visibleRects(), ...previewRects()] : null;
    // …und unter dem Hals liegt dasselbe Glas wie unter Panel und Balken (neckScene.ts).
    const neck = animating ? neckScene() : null;
    return api
      .setDockLayout({ x: rect.left, y: rect.top, width: rect.width, height: rect.height }, expanded, panelRects(), glass, neck)
      .catch((err) => api.reportError("Dock-Layout", err));
  }
  const glassFollow = createGlassFollow(layout);
  onMount(() => () => glassFollow.stop());
  // Panel auf/zu → das Glas begleitet die Blase.
  $effect(() => {
    void panels.visible;
    glassFollow.follow(BUBBLE_FOLLOW_MS);
  });

  /** Offene Panels über dem Balken, die klickbar sein müssen (Vorschau, Mini-Player, …). */
  function panelRects(): BarRect[] {
    return [...panels.rects(), ...previewRects()];
  }

  function previewRects(): BarRect[] {
    // bind:this setzt beim Ausblenden null – dann gibt es die Vorschau nicht mehr.
    if (!previewItem || !previewElement) return [];
    const r = previewElement.getBoundingClientRect();
    return [{ x: r.left, y: r.top, width: r.width, height: r.height }];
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
    // Lichtfleck (liquid.css) folgt der Maus – direkt am Element, kein Svelte-Zustand.
    bar.style.setProperty("--light-x", `${event.clientX - bar.getBoundingClientRect().left}px`);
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

  // --- Glas-Kontextmenü (Rechtsklick) ---
  function openMenu(item: DockItem, index: number) {
    hover.close();
    const el = iconElements[index];
    const center = el && bar ? bar.getBoundingClientRect().left + el.offsetLeft + el.offsetWidth / 2 : 0;
    panels.toggleMenu(normalizePath(item.path), center);
  }
  // Einträge immer aus dem aktuellen Stand (Fenster können kommen und gehen, während es offen ist).
  const menu = $derived.by(() => {
    const item = items.find((i) => normalizePath(i.path) === panels.menuPath);
    if (!item) return null;
    const fail = (what: string) => (err: unknown) => api.reportError(`${item.name}: ${what}`, err);
    return {
      item,
      icon: icons[normalizePath(item.path)],
      entries: menuEntries(item, {
        open: () => activate(item),
        launchNew: () => api.launchNew(item.path).catch(fail("neues Fenster")),
        togglePin: () =>
          (item.pinned ? api.unpinApp(item.path) : api.pinApp(item.path)).then((list) => (pinned = list)).catch(fail("anheften/lösen")),
        showInFolder: () => api.showInFolder(item.path).catch(fail("Speicherort öffnen")),
        quit: () => api.quitApp(item.path).catch(fail("beenden")),
      }),
    };
  });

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

<DockPanels {panels} {control} {tray} {now} {musicMode} {lyrics} {menu} {timer} {jarvis} onlayout={sendLayout} />

<div class="dock">
  <div
    class="bar"
    role="toolbar"
    tabindex="-1"
    aria-label="Dock"
    bind:this={bar}
    style:--spread="{spread}px"
    style:--pulse-rgb={now.accent ? `${now.accent.r}, ${now.accent.g}, ${now.accent.b}` : null}
    use:dockPulse
    onpointerdowncapture={(e) => {
      // Ab hier wächst das Panel, das dieser Klick öffnet (morph.ts).
      const target = (e.target as Element).closest("button, [role='button'], .dock-icon") ?? (e.target as Element);
      const r = target.getBoundingClientRect();
      setMorphAnchor(r.left + r.width / 2);
    }}
    onpointerenter={onPointerEnter}
    onpointermove={onPointerMove}
    onpointerleave={onPointerLeave}
  >
    <!-- Lichtkante + spiegelnder Ring in eigener Ebene: PanelNeck blendet sie dort aus, wo der Hals ansetzt. -->
    <span class="bar-rims" aria-hidden="true"><span class="glass-rim"></span></span>
    <span class="leading" style:transform="translateX({-spread}px)">
      <StartButton />
      <SearchButton />
      {#if jarvis.available}
        <JarvisButton {jarvis} onopen={panels.openJarvis} />
      {/if}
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
        quiet={panels.open !== null}
        bind:element={iconElements[i]}
        onactivate={() => activate(item)}
        onmenu={() => openMenu(item, i)}
        onhover={(inside) =>
          inside ? hover.iconEnter(normalizePath(item.path), item.running && item.windows.length > 0) : hover.iconLeave()}
      />
    {/each}
    <span class="trailing" style:transform="translateX({spread}px)">
      <span class="divider"></span>
      <MediaWidget {now} miniOpen={panels.open === "mini"} showLyrics={lyrics.enabled} ontoggleplayer={() => panels.toggle("mini")} />
      <TrayIcons {tray} open={panels.open === "tray"} ontoggle={panels.toggleTray} />
      {#if timer.active}
        <TimerPill {timer} onclick={() => panels.toggleControl(bar.getBoundingClientRect().right, "timer")} />
      {/if}
      <StatusIcons
        {control}
        open={panels.open === "control"}
        ontoggle={() => panels.toggleControl(bar.getBoundingClientRect().right)}
        onvolume={() => panels.flashVolume(bar.getBoundingClientRect().right)}
      />
      <Clock onclick={() => panels.toggleControl(bar.getBoundingClientRect().right, "calendar")} />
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
    background: var(--glass-sheen), var(--glass-tint);
    isolation: isolate; /* .bar-rims (z-index -1) liegt über dem Hintergrund, unter den Icons */
    outline: none;
  }
  .bar-rims {
    position: absolute;
    inset: 0;
    z-index: -1;
    border-radius: inherit;
    pointer-events: none;
    box-shadow:
      inset 0 0 0 1px var(--glass-edge),
      inset 0 1px 0 rgba(255, 255, 255, 0.3);
    /* Lücke, wo der Hals zum Panel ansetzt (setzt PanelNeck.svelte, sonst none) */
    -webkit-mask-image: var(--neck-mask, none);
    mask-image: var(--neck-mask, none);
  }
  /* Visualizer: Rand leuchtet zum Bass, die Unterkante glimmt zu Mitten/Höhen. Farbe = Cover-Farbe,
     mit Weiß aufgehellt (dunkle Cover würden sonst im Glas verschwinden). Nur innen – die
     Fensterregion schneidet alles außerhalb des Balkens ab. */
  .bar::after {
    --pulse: color-mix(in srgb, rgb(var(--pulse-rgb, 255, 255, 255)) 55%, white);
    content: "";
    position: absolute;
    inset: 0;
    border-radius: inherit;
    pointer-events: none;
    opacity: 0;
    box-shadow:
      inset 0 0 0 2px var(--pulse),
      inset 0 0 calc(8px + var(--bass, 0) * 26px) color-mix(in srgb, var(--pulse) calc(30% + var(--bass, 0) * 50%), transparent),
      inset 0 calc(-3px - var(--mid, 0) * 8px) calc(6px + var(--high, 0) * 12px) -3px color-mix(in srgb, var(--pulse) 70%, transparent);
    transition: opacity 0.5s ease;
  }
  .bar:global(.live)::after {
    opacity: calc(0.2 + var(--bass, 0) * 0.8);
    transition: opacity 0.06s linear;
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
