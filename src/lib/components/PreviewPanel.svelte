<script lang="ts">
  // Fenster-Vorschau über einem Dock-Icon: eine Karte pro Fenster.
  // Die Karten sind nur Rahmen – das eigentliche Bild (live!) malt Windows über
  // den DWM genau in die Platzhalter, deren Position wir an Rust melden.
  import { liquidLight } from "../liquidLight";
  import { tick } from "svelte";
  import * as api from "../api";
  import type { DockItem, ThumbRect, WindowPreview } from "../types";

  interface Props {
    item: DockItem;
    icon: string | undefined;
    /** Mitte des Icons (CSS-Pixel im Fenster) – darüber erscheint die Vorschau. */
    anchorX: number;
    element?: HTMLDivElement;
    onlayout: () => void;
    onfocus: (hwnd: number) => void;
    onclosewindow: (hwnd: number) => void;
    onpointerenter: () => void;
    onpointerleave: () => void;
  }

  let { item, icon, anchorX, element = $bindable(), onlayout, onfocus, onclosewindow, onpointerenter, onpointerleave }: Props =
    $props();

  const THUMB_HEIGHT = 110;
  const MARGIN = 8;

  let previews = $state<WindowPreview[]>([]);
  let left = $state(0);
  const placeholders: HTMLDivElement[] = $state([]);

  /** Breite der Miniatur nach Seitenverhältnis, in sinnvollen Grenzen. */
  const thumbWidth = (p: WindowPreview) => Math.round(Math.min(200, Math.max(90, (THUMB_HEIGHT * p.width) / p.height)));

  // Fenster der App neu beschreiben, sobald sich ihre Fensterliste ändert.
  const windowsKey = $derived(item.windows.join(","));
  $effect(() => {
    const windows = windowsKey ? windowsKey.split(",").map(Number) : [];
    api
      .describeWindows(windows)
      .then((list) => (previews = list))
      .catch((err) => api.reportError("Vorschau laden", err));
  });

  // Nach jedem Neuzeichnen: Panel über dem Icon ausrichten, dann Miniaturen platzieren.
  $effect(() => {
    void previews.length;
    void anchorX;
    place();
  });

  async function place() {
    await tick();
    if (!element) return;
    const width = element.offsetWidth;
    left = Math.min(Math.max(anchorX - width / 2, MARGIN), window.innerWidth - width - MARGIN);
    await tick();
    const rects: ThumbRect[] = [];
    previews.forEach((p, i) => {
      const r = placeholders[i]?.getBoundingClientRect();
      if (r) rects.push({ hwnd: p.hwnd, x: r.left, y: r.top, width: r.width, height: r.height });
    });
    onlayout();
    api.showThumbnails(rects).catch((err) => api.reportError("Miniaturen zeigen", err));
  }

  // Vorschau zu → Miniaturen weg.
  $effect(() => () => {
    api.showThumbnails([]).catch((err) => api.reportError("Miniaturen entfernen", err));
  });
</script>

<div
  class="preview lg"
  use:liquidLight
  role="menu"
  tabindex="-1"
  aria-label="Fenster von {item.name}"
  bind:this={element}
  style:left="{left}px"
  {onpointerenter}
  {onpointerleave}
>
  {#each previews as p, i (p.hwnd)}
    <div
      class="card"
      role="menuitem"
      tabindex="-1"
      onclick={() => onfocus(p.hwnd)}
      onkeydown={(e) => e.key === "Enter" && onfocus(p.hwnd)}
    >
      <div class="thumb" bind:this={placeholders[i]} style:width="{thumbWidth(p)}px" style:height="{THUMB_HEIGHT}px">
        <!-- Nur sichtbar, wenn Windows kein Bild liefert (z. B. minimiert). -->
        {#if icon}<img src={icon} alt="" draggable="false" />{/if}
      </div>
      <div class="title-row" style:width="{thumbWidth(p)}px">
        <span class="title">{p.title || item.name}</span>
        <button
          class="close"
          aria-label="Fenster schließen"
          onclick={(e) => {
            e.stopPropagation();
            onclosewindow(p.hwnd);
          }}>×</button
        >
      </div>
    </div>
  {/each}
</div>

<style>
  .preview {
    position: fixed;
    bottom: 140px;
    display: flex;
    gap: 6px;
    padding: 8px;
    /* Glas: Klasse „lg“ (styles/material.css), Unschärfe dahinter: panel_glass.rs.
       Kein Außenschatten: die Fensterregion würde ihn hart abschneiden. */
    pointer-events: auto;
    color: #fff;
    font: 12px "Segoe UI Variable Text", "Segoe UI", sans-serif;
  }
  .card {
    display: flex;
    flex-direction: column;
    gap: 6px;
    padding: 6px;
    border-radius: calc(var(--panel-radius) - 8px); /* konzentrisch zum Panel (Abstand 8 px) */
    cursor: default;
    outline: none;
  }
  .card:hover {
    background: rgba(255, 255, 255, 0.12);
  }
  .thumb {
    display: grid;
    place-items: center;
    border-radius: 4px;
    background: rgba(255, 255, 255, 0.05);
  }
  .thumb img {
    width: 40px;
    height: 40px;
    opacity: 0.7;
  }
  .title-row {
    display: flex;
    align-items: center;
    gap: 4px;
  }
  .title {
    flex: 1;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .close {
    width: 20px;
    height: 20px;
    padding: 0;
    border: none;
    border-radius: 4px;
    background: transparent;
    color: #fff;
    font-size: 15px;
    line-height: 1;
    opacity: 0;
  }
  .card:hover .close {
    opacity: 0.8;
  }
  .close:hover {
    opacity: 1;
    background: rgba(232, 17, 35, 0.9);
  }
</style>
