<script lang="ts">
  // Zeichnet beim Öffnen/Schließen eines Panels den flüssigen Hals zwischen Balken und Panel
  // (Geometrie: neck.ts). Läuft nur während der Blasen-Animation per requestAnimationFrame,
  // setzt die Pfade direkt am SVG (kein Svelte-Zustand pro Bild).
  import { bubblesOff, BUBBLE_IN_MS, BUBBLE_OUT_MS } from "../bubble";
  import type { DockPanels } from "../dockPanels.svelte";
  import { detachIn, detachOut, neckPaths } from "../neck";

  let { panels }: { panels: DockPanels } = $props();

  let fillPath: SVGPathElement;
  let edgePath: SVGPathElement;
  let run = 0;
  let shown: HTMLElement | undefined;

  function animate(getEl: () => HTMLElement | undefined, leave: boolean) {
    const id = ++run;
    const duration = leave ? BUBBLE_OUT_MS : BUBBLE_IN_MS;
    const start = performance.now();
    const frame = (now: number) => {
      if (id !== run) return;
      const t = Math.min(1, (now - start) / duration);
      const el = getEl();
      const bar = document.querySelector(".bar");
      let paths = { fill: "", edges: "" };
      if (el?.isConnected && bar) {
        const p = el.getBoundingClientRect();
        const b = bar.getBoundingClientRect();
        if (p.width > 0 && b.width > 0) {
          const cx = Math.min(b.right - 40, Math.max(b.left + 40, p.left + p.width / 2));
          const geometry = { cx, top: p.bottom, bottom: b.top, width: p.width };
          paths = neckPaths(geometry, leave ? detachOut(t) : detachIn(t));
        }
      }
      fillPath.setAttribute("d", paths.fill);
      edgePath.setAttribute("d", paths.edges);
      if (t < 1) requestAnimationFrame(frame);
    };
    requestAnimationFrame(frame);
  }

  $effect(() => {
    const name = panels.visible;
    if (bubblesOff()) return;
    if (name) {
      animate(() => (shown = panels.elements[name] ?? shown), false);
    } else if (shown) {
      const leaving = shown;
      shown = undefined;
      animate(() => leaving, true);
    }
  });
</script>

<svg class="neck" aria-hidden="true">
  <!-- gleiche Tönung wie das Panel, darüber ein heller Glas-Schimmer (Linse) -->
  <path bind:this={fillPath} class="fill" d="" />
  <path bind:this={edgePath} class="edge" d="" />
</svg>

<style>
  .neck {
    position: fixed;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
    overflow: visible;
    z-index: 5;
  }
  .fill {
    fill: var(--panel-bg);
    filter: drop-shadow(0 0 6px rgb(255 255 255 / 0.25));
  }
  .edge {
    fill: none;
    stroke: rgba(255, 255, 255, 0.6);
    stroke-width: 1.2;
    filter: drop-shadow(0 0 2px rgba(255, 255, 255, 0.35));
  }
</style>
