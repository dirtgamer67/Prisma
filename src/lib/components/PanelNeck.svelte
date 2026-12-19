<script lang="ts">
  // Zeichnet beim Öffnen/Schließen eines Panels den flüssigen Hals zwischen Balken und Panel
  // (Geometrie: neck.ts). Läuft nur während der Blasen-Animation per requestAnimationFrame,
  // setzt die Pfade direkt am SVG (kein Svelte-Zustand pro Bild).
  import { bubblesOff, BUBBLE_IN_MS, BUBBLE_OUT_MS } from "../bubble";
  import type { DockPanels } from "../dockPanels.svelte";
  import { wobbleBar } from "../dockJelly";
  import { clippedShape } from "../morph";
  import { BREAK_AT, detachIn, detachOut, neckPaths } from "../neck";

  let { panels }: { panels: DockPanels } = $props();

  let fillPath: SVGPathElement;
  let shinePath: SVGPathElement;
  let edgePath: SVGPathElement;
  let run = 0;
  let shown: HTMLElement | undefined;

  function animate(getEl: () => HTMLElement | undefined, leave: boolean) {
    const id = ++run;
    const duration = leave ? BUBBLE_OUT_MS : BUBBLE_IN_MS;
    const start = performance.now();
    let wobbled = false;
    const frame = (now: number) => {
      if (id !== run) return;
      const t = Math.min(1, (now - start) / duration);
      const el = getEl();
      const bar = document.querySelector(".bar");
      let paths = { fill: "", edges: "" };
      if (el?.isConnected && bar instanceof HTMLElement) {
        const p = clippedShape(el);
        const b = bar.getBoundingClientRect();
        if (p.width > 0 && b.width > 0) {
          // unter der Mitte der Form (die über dem angeklickten Knopf beginnt)
          const cx = Math.min(b.right - 20, Math.max(b.left + 20, p.x + p.width / 2));
          const geometry = { cx, top: p.y + p.height, bottom: b.top, width: p.width, radius: p.radius };
          const progress = leave ? detachOut(t) : detachIn(t);
          paths = neckPaths(geometry, progress);
          // Das Dock wackelt mit: wenn der Tropfen abreißt bzw. am Ende eingesogen wird.
          if (!wobbled && (leave ? t >= 0.97 : progress >= BREAK_AT)) {
            wobbled = true;
            wobbleBar(bar, cx - b.left);
          }
        }
      }
      fillPath.setAttribute("d", paths.fill);
      shinePath.setAttribute("d", paths.fill);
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
  <defs>
    <!-- Glasröhre: helle Ränder, dunklere Mitte, leichte Kaustik – wie die dicke Kante der Panels -->
    <linearGradient id="neck-shine" x1="0" y1="0" x2="1" y2="0">
      <stop offset="0" stop-color="#fff" stop-opacity="0.42" />
      <stop offset="0.16" stop-color="#fff" stop-opacity="0.1" />
      <stop offset="0.5" stop-color="#000" stop-opacity="0.12" />
      <stop offset="0.84" stop-color="#fff" stop-opacity="0.1" />
      <stop offset="1" stop-color="#fff" stop-opacity="0.36" />
    </linearGradient>
    <!-- Lichtkante läuft oben und unten weich aus (keine harten Spitzen) -->
    <linearGradient id="neck-edge" x1="0" y1="0" x2="0" y2="1">
      <stop offset="0" stop-color="#fff" stop-opacity="0" />
      <stop offset="0.35" stop-color="#fff" stop-opacity="0.75" />
      <stop offset="0.65" stop-color="#fff" stop-opacity="0.75" />
      <stop offset="1" stop-color="#fff" stop-opacity="0" />
    </linearGradient>
  </defs>
  <path bind:this={fillPath} class="fill" d="" />
  <path bind:this={shinePath} class="shine" d="" />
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
  .shine {
    fill: url(#neck-shine);
  }
  .edge {
    fill: none;
    stroke: url(#neck-edge);
    stroke-width: 1.4;
    stroke-linecap: round;
    filter: drop-shadow(0 0 2px rgba(255, 255, 255, 0.35));
  }
</style>
