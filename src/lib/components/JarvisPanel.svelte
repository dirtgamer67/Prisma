<script lang="ts">
  // Glas-Panel über der Jarvis-Kugel: was er gerade tut, was er verstanden hat, seine Antwort und
  // Rückfragen mit Ja/Nein. Ist die Antwort fertig und Jarvis wieder ruhig, geht es nach einer Weile
  // von selbst zu (nicht, solange die Maus darüber ist).
  import { reportError, toggleSearch } from "../api";
  import { bubble } from "../bubble";
  import { liquidLight } from "../liquidLight";
  import type { Jarvis } from "../jarvisState.svelte";

  interface Props {
    jarvis: Jarvis;
    /** x-Mitte der Kugel im Dock. */
    centerX: number;
    element?: HTMLDivElement;
    onlayout: () => void;
    onclose: () => void;
  }
  let { jarvis, centerX, element = $bindable(), onlayout, onclose }: Props = $props();

  const WIDTH = 380;
  const CLOSE_AFTER_MS = 15_000;
  const left = $derived(Math.max(8, Math.min(window.innerWidth - WIDTH - 8, centerX - WIDTH / 2)));
  const view = $derived(jarvis.view);
  const busy = $derived(view.zustand === "versteht" || view.zustand === "denkt" || view.zustand === "spricht");
  let hovered = $state(false);
  let answerBox = $state<HTMLDivElement>();

  // Fertig und ruhig → nach 15 s zu.
  $effect(() => {
    if (!view.fertig || busy || view.frage || hovered) return;
    const timer = setTimeout(onclose, CLOSE_AFTER_MS);
    return () => clearTimeout(timer);
  });

  // Lange Antwort: immer das Ende zeigen.
  $effect(() => {
    void view.antwort;
    if (answerBox) answerBox.scrollTop = answerBox.scrollHeight;
  });

  $effect(() => {
    if (!element) return;
    const observer = new ResizeObserver(() => onlayout());
    observer.observe(element);
    return () => observer.disconnect();
  });
</script>

<div
  class="jarvis-panel lg"
  role="region"
  aria-label="Jarvis"
  aria-live="polite"
  use:liquidLight
  use:jarvis.level
  bind:this={element}
  style:left="{left}px"
  style:width="{WIDTH}px"
  style:--jarvis-color={view.farbe}
  in:bubble|global
  out:bubble|global={{ leave: true }}
  onintroend={onlayout}
  onpointerenter={() => (hovered = true)}
  onpointerleave={() => (hovered = false)}
>
  <header>
    <span class="orb z-{view.zustand}" class:off={!jarvis.connected} aria-hidden="true"></span>
    <span class="status">{view.status}</span>
    {#if busy}
      <button class="lg-chip small" onclick={() => jarvis.act("stopp")}>Stopp</button>
    {/if}
    <button class="lg-chip small" title="Jarvis schreiben (Schnellsuche, Alt+Leertaste)" onclick={() => toggleSearch().catch((err) => reportError("Suche öffnen", err))}>Schreiben</button>
    <button class="lg-chip small" title="Jarvis-Fenster zeigen/verstecken" onclick={() => jarvis.act("fenster")}>Fenster</button>
  </header>

  {#if view.du}
    <p class="you">„{view.du}“</p>
  {/if}

  {#if view.antwort}
    <div class="answer" bind:this={answerBox}>{view.antwort}</div>
  {:else if !jarvis.connected && view.zustand !== "startet"}
    <p class="hint">Jarvis läuft gerade nicht. Klick auf die Kugel startet ihn.</p>
  {:else if !view.du}
    <p class="hint">Sag „Jarvis“ – oder schreib ihm: Alt+Leertaste, Frage tippen, Enter.</p>
  {/if}

  {#if view.frage}
    <div class="question">
      <span>{view.frage}</span>
      <div class="choices">
        <button class="lg-chip active" onclick={() => jarvis.act("antwort", true)}>Ja</button>
        <button class="lg-chip" onclick={() => jarvis.act("antwort", false)}>Nein</button>
      </div>
    </div>
  {/if}

  {#if view.meldung}
    <p class="note">{view.meldung}</p>
  {/if}
</div>

<style>
  .jarvis-panel {
    --jarvis-level: 0;
    position: fixed;
    bottom: 82px;
    display: flex;
    flex-direction: column;
    gap: 10px;
    padding: 14px 16px;
    box-sizing: border-box;
    color: #fff;
    font-family: "Segoe UI Variable Text", "Segoe UI", sans-serif;
    font-size: 13px;
    /* Glas: Klasse „lg“ (styles/material.css), Unschärfe dahinter: panel_glass.rs. */
    pointer-events: auto;
    transform-origin: bottom center;
  }
  header {
    display: flex;
    align-items: center;
    gap: 10px;
  }
  .status {
    flex: 1;
    font-weight: 600;
    color: rgba(255, 255, 255, 0.9);
  }
  .orb {
    flex: none;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background:
      radial-gradient(circle at 34% 28%, rgb(255 255 255 / 0.85) 0 9%, transparent 30%),
      radial-gradient(circle at 50% 55%, color-mix(in srgb, var(--jarvis-color) 55%, white), var(--jarvis-color) 45%, color-mix(in srgb, var(--jarvis-color) 35%, black));
    /* nur transform/opacity animieren (siehe JarvisButton) */
    transform: scale(calc(1 + var(--jarvis-level) * 0.3));
    transition: transform 0.07s linear;
  }
  .orb.off {
    opacity: 0.55;
  }
  .orb.z-denkt {
    animation: think 1.1s ease-in-out infinite;
  }
  @keyframes think {
    50% {
      transform: scale(1.15);
    }
  }
  button {
    border: 0;
    border-radius: 8px;
    color: inherit;
    font: inherit;
    cursor: default;
  }
  .small {
    padding: 3px 10px;
    font-size: 12px;
  }
  .you {
    margin: 0;
    color: rgba(255, 255, 255, 0.6);
    font-style: italic;
  }
  .answer {
    max-height: 220px;
    overflow-y: auto;
    line-height: 1.5;
    font-size: 14px;
    white-space: pre-wrap;
    user-select: text;
  }
  .hint,
  .note {
    margin: 0;
    color: rgba(255, 255, 255, 0.6);
    font-size: 12px;
  }
  .note {
    color: #ffd27a;
  }
  .question {
    display: flex;
    flex-direction: column;
    gap: 8px;
    padding: 10px 12px;
    border-radius: 10px;
    background: color-mix(in srgb, var(--jarvis-color) 14%, transparent);
    box-shadow: inset 0 0 0 1px color-mix(in srgb, var(--jarvis-color) 35%, transparent);
  }
  .choices {
    display: flex;
    gap: 8px;
  }
  .choices button {
    padding: 5px 18px;
  }
  @media (prefers-reduced-motion: reduce) {
    .orb {
      animation: none !important;
      scale: 1;
    }
  }
</style>
