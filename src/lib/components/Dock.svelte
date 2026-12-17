<script lang="ts">
  import { onMount } from "svelte";
  import * as api from "../api";
  import { showItemMenu } from "../contextMenu";
  import { buildDockItems, normalizePath } from "../dockItems";
  import { DEFAULT_MAGNIFY, magnify, type IconTransform } from "../magnify";
  import { createPreviewHover, DEFAULT_PREVIEW_DELAYS } from "../previewHover";
  import type { DockItem, PinnedApp, RunningState } from "../types";
  import Clock from "./Clock.svelte";
  import DockIcon from "./DockIcon.svelte";
  import PreviewPanel from "./PreviewPanel.svelte";
  import StartButton from "./StartButton.svelte";

  /** So lange bleibt der klickbare Bereich nach dem Verlassen groß (Icons schrumpfen noch). */
  const SHRINK_DELAY_MS = 220;

  let pinned = $state<PinnedApp[]>([]);
  let running = $state<RunningState>({ apps: [], activePath: null });
  let icons = $state<Record<string, string>>({});
  let launching = $state<Record<string, boolean>>({});
  let pointerX = $state<number | null>(null);
  let expanded = false;
  let pointerInBar = false;
  let bar: HTMLDivElement;
  let previewElement = $state<HTMLDivElement>();
  let iconElements = $state<HTMLButtonElement[]>([]);

  const groups = $derived(buildDockItems(pinned, running));
  const items = $derived([...groups.pinned, ...groups.others]);

  // Mittelpunkte der Icons ohne Vergrößerung (offsetLeft ignoriert transform).
  const transforms: IconTransform[] = $derived.by(() => {
    const centers = items.map((_, i) => {
      const el = iconElements[i];
      return el ? el.offsetLeft + el.offsetWidth / 2 : 0;
    });
    return magnify(centers, pointerX, DEFAULT_MAGNIFY);
  });

  // Zusätzliche Breite eines vergrößerten Icons.
  const extraOf = (t: IconTransform) => DEFAULT_MAGNIFY.baseSize * (t.scale - 1);
  // Um so viel wächst die Icon-Reihe nach links und rechts → Balken wächst mit, Uhr rückt nach rechts.
  const spread = $derived.by(() => {
    const last = transforms.at(-1);
    return last ? Math.round(last.shift + extraOf(last) / 2) : 0;
  });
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
    const panel = previewItem && previewElement ? previewElement.getBoundingClientRect() : null;
    const preview = panel ? { x: panel.left, y: panel.top, width: panel.width, height: panel.height } : null;
    api
      .setDockLayout({ x: rect.left, y: rect.top, width: rect.width, height: rect.height }, expanded, preview)
      .catch((err) => api.reportError("Dock-Layout", err));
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

  // --- Maus: Position höchstens einmal pro Bild auswerten ---
  let frame = 0;
  let lastClientX = 0;
  function onPointerMove(event: PointerEvent) {
    lastClientX = event.clientX;
    if (frame) return;
    frame = requestAnimationFrame(() => {
      frame = 0;
      pointerX = lastClientX - bar.getBoundingClientRect().left;
    });
  }
  function onPointerEnter(event: PointerEvent) {
    pointerInBar = true;
    updateExpanded();
    onPointerMove(event);
  }
  function onPointerLeave() {
    cancelAnimationFrame(frame);
    frame = 0;
    pointerX = null;
    pointerInBar = false;
    updateExpanded();
  }

  /** Spielmodus an/aus: Maus ist woanders → Vergrößerung und Vorschau zurücksetzen. */
  function resetHover() {
    hover.close();
    onPointerLeave();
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
    transition: padding var(--magnify-speed) ease-out;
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
    transition: transform var(--magnify-speed) ease-out;
  }
  .divider {
    align-self: center;
    width: 1px;
    height: 36px;
    margin: 0 4px;
    background: rgba(255, 255, 255, 0.25);
    transition: transform var(--magnify-speed) ease-out;
  }
</style>
