<script lang="ts">
  // Zeichnet beim Öffnen/Schließen eines Panels den flüssigen Hals zwischen Balken und Panel.
  // Panel, Hals und Balken sind dabei EINE Form (glassMerge.ts, Ablauf: neckFlow.ts): hier wird
  // nur der Hals selbst gezeichnet; wo er ansetzt, blenden Panel und Balken ihre Lichtkante aus
  // (CSS-Variable --neck-mask), seine eigene Lichtkante führt sie weiter. Läuft nur während der
  // Blasen-Animation per requestAnimationFrame und setzt die Pfade direkt am SVG.
  // Leistung: pro Bild erst ALLES messen, dann schreiben (sonst rechnet der Browser das Layout
  // mitten im Bild neu), die Maske direkt an die Kanten-Elemente (eine Variable am Balken oder
  // Panel ließe alle Icons bzw. den ganzen Panel-Inhalt neu stylen), kein SVG-Weichzeichner.
  import { bubblesOff, BUBBLE_IN_MS, BUBBLE_OUT_MS } from "../bubble";
  import type { DockPanels } from "../dockPanels.svelte";
  import { wobbleBar } from "../dockJelly";
  import { clippedShape, morphProgress } from "../morph";
  import { neckOutline, type RoundBox } from "../glassMerge";
  import { neckState } from "../neckFlow";
  import { setNeckScene } from "../neckScene";

  let { panels }: { panels: DockPanels } = $props();

  let fillPath: SVGPathElement;
  let rimPath: SVGPathElement;
  let run = 0;
  let shown: HTMLElement | undefined;

  /** Lücke in der Lichtkante: weiche Ellipse über dem Fuß des Halses (x in px des Elements). */
  //  `reach` = wie weit der Hals herausragt: kleine Nasen öffnen die Kante nur ein wenig.
  function footMask(from: number, to: number, atBottom: boolean, reach: number): string {
    const rx = Math.max(4, (to - from) / 2 + 7);
    const at = `${((from + to) / 2).toFixed(1)}px ${atBottom ? "100%" : "0%"}`;
    const keep = (1 - Math.min(1, reach / 8)).toFixed(3);
    return `radial-gradient(${rx.toFixed(1)}px 10px at ${at}, rgb(0 0 0 / ${keep}) 45%, #000 100%)`;
  }

  /** Kanten-Element samt Lage (vorab gemessen): x-Anfang auf dem Bildschirm, Gelee-scale. */
  interface Rim {
    el: HTMLElement;
    left: number;
    k: number;
  }

  function measureRim(el: HTMLElement | null): Rim | null {
    if (!el) return null;
    const r = el.getBoundingClientRect();
    return { el, left: r.left, k: el.offsetWidth > 0 ? r.width / el.offsetWidth : 1 };
  }

  /** Nur schreiben (gemessen wurde vorher) – und nur, wenn sich der Wert ändert. */
  function setMask(rim: Rim | null, foot: [number, number] | null, atBottom: boolean, reach = 0) {
    if (!rim) return;
    const value = foot && reach >= 0.5 ? footMask((foot[0] - rim.left) / rim.k, (foot[1] - rim.left) / rim.k, atBottom, reach) : "";
    if (rim.el.style.getPropertyValue("--neck-mask") === value) return;
    if (value) rim.el.style.setProperty("--neck-mask", value);
    else rim.el.style.removeProperty("--neck-mask");
  }

  function animate(getEl: () => HTMLElement | undefined, leave: boolean) {
    const id = ++run;
    const duration = leave ? BUBBLE_OUT_MS : BUBBLE_IN_MS;
    const start = performance.now();
    let wasConnected = false;
    let wobbled = false;
    let barRadius: number | null = null; // einmal lesen: getComputedStyle pro Bild kostet
    const rims = new Set<HTMLElement>();
    const clear = () => {
      fillPath.setAttribute("d", "");
      rimPath.setAttribute("d", "");
      setNeckScene(null);
      for (const el of rims) el.style.removeProperty("--neck-mask");
      rims.clear();
    };
    const frame = () => {
      if (id !== run) return;
      const el = getEl();
      // Derselbe Fortschritt wie die sichtbare Blase (bubble.ts), sonst eigene Uhr.
      const t = Math.min(1, (el && morphProgress(el)) ?? (performance.now() - start) / duration);
      const bar = document.querySelector(".bar");
      if (!el?.isConnected || !(bar instanceof HTMLElement)) {
        clear();
        return;
      }
      // --- erst messen ---
      const p = clippedShape(el);
      const b = bar.getBoundingClientRect();
      barRadius ??= parseFloat(getComputedStyle(bar).borderTopLeftRadius) || 0;
      const barRim = measureRim(bar.querySelector<HTMLElement>(":scope > .bar-rims"));
      const panelRim = measureRim(el.querySelector<HTMLElement>(":scope > .morph-body > .morph-rim"));
      // --- dann schreiben ---
      for (const rim of [barRim, panelRim]) if (rim) rims.add(rim.el);
      const barBox: RoundBox = { x: b.left, y: b.top, width: b.width, height: b.height, radius: barRadius };
      const state = neckState({ x: p.x, y: p.y, width: p.width, height: p.height, radius: p.radius }, barBox, t, leave);
      if (!state) {
        clear();
      } else {
        const outline = neckOutline(state.scene, 1.5);
        fillPath.setAttribute("d", outline.fill);
        rimPath.setAttribute("d", outline.rim);
        setNeckScene(state.scene);
        setMask(barRim, outline.barFoot, false, outline.barReach);
        setMask(panelRim, outline.panelFoot, true, outline.panelReach);
        // Das Dock wackelt mit: wenn der Hals reißt bzw. am Ende eingesogen wird.
        if (!wobbled && (leave ? t >= 0.97 : wasConnected && !state.connected)) {
          wobbled = true;
          wobbleBar(bar, state.scene.lower.x - b.left);
        }
        wasConnected = state.connected;
      }
      if (t < 1) requestAnimationFrame(frame);
      else clear();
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
    <!-- Lichtkante wie am Panel: dunkle Fuge innen, heller Rand, weiches Innenlicht.
         Alles innerhalb der Fläche (clipPath), damit es nahtlos an die Kanten von Panel und
         Balken anschließt. -->
    <clipPath id="neck-inside">
      <use href="#neck-fill" />
    </clipPath>
  </defs>
  <path id="neck-fill" bind:this={fillPath} class="fill" d="" />
  <g clip-path="url(#neck-inside)">
    <use href="#neck-rim" class="glow" />
    <use href="#neck-rim" class="glow core" />
    <use href="#neck-rim" class="groove" />
    <path id="neck-rim" bind:this={rimPath} class="edge" d="" />
  </g>
</svg>

<style>
  .neck {
    position: fixed;
    inset: 0;
    width: 100%;
    height: 100%;
    pointer-events: none;
    overflow: visible;
    /* Kein z-index: liegt so (DOM-Reihenfolge) über den Panels, aber unter dem Dock – vergrößerte
       Icons ragen aus dem Balken nach oben und stehen VOR dem Hals (Glas unter Inhalt). Darüber
       lief er quer über das Icon → Flackern beim Öffnen des Menüs. */
  }
  /* Gleiche Farbe wie Panel und Balken (--glass-tint = --panel-bg, theme.ts). */
  .fill {
    fill: var(--panel-bg);
  }
  .edge,
  .glow,
  .groove {
    fill: none;
    stroke-linecap: round;
    stroke-linejoin: round;
  }
  /* 1 px heller Rand (die Hälfte des Strichs liegt außerhalb und wird abgeschnitten) */
  .edge {
    stroke: rgb(255 255 255 / 0.34);
    stroke-width: 2.2;
  }
  /* dunkle Fuge direkt innerhalb der Kante = Glas-Dicke */
  .groove {
    stroke: rgb(0 0 0 / 0.14);
    stroke-width: 5;
  }
  /* Licht sammelt sich innen an der Kante (wie die Linse am Panel-Rand): zwei breite, schwache
     Striche übereinander statt Weichzeichner (der würde jedes Bild neu gerechnet). */
  .glow {
    stroke: rgb(255 255 255 / 0.07);
    stroke-width: 14;
  }
  .glow.core {
    stroke: rgb(255 255 255 / 0.08);
    stroke-width: 7;
  }
</style>
