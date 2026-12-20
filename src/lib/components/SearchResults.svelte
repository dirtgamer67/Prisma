<script lang="ts">
  // Ergebnisliste der Suche (Schnellsuche und Startmenü): Icons, Auswahl, Klick öffnet.
  import * as api from "../api";
  import { activate } from "../search/activate";
  import type { SearchResult } from "../search/results";

  let { results, selected = $bindable(0) }: { results: SearchResult[]; selected?: number } = $props();

  let icons = $state<Record<string, string>>({});
  let list = $state<HTMLUListElement>();

  $effect(() => {
    for (const result of results) {
      if ((result.kind === "app" || result.kind === "file") && !(result.path in icons)) {
        const path = result.path;
        icons[path] = ""; // nur einmal anfragen
        api
          .getIcon(path)
          .then((url) => (icons[path] = url))
          .catch(() => {}); // kein Icon → Platzhalter (Fehler steht im Rust-Log)
      }
    }
  });

  // Gewähltes Ergebnis beim Blättern mit ↑/↓ sichtbar halten.
  $effect(() => {
    list?.children[selected]?.scrollIntoView({ block: "nearest" });
  });
</script>

<ul bind:this={list}>
  {#each results as result, i (result.kind + result.title + i)}
    <li>
      <button class:selected={i === selected} onmouseenter={() => (selected = i)} onclick={() => activate(result)}>
        <span class="icon">
          {#if (result.kind === "app" || result.kind === "file") && icons[result.path]}
            <img src={icons[result.path]} alt="" />
          {:else if result.kind === "answer"}
            =
          {:else if result.kind === "jarvis"}
            <span class="jarvis-orb"></span>
          {:else if result.kind === "web"}
            <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="1.8" aria-hidden="true">
              <circle cx="12" cy="12" r="9" /><path d="M3 12h18M12 3a14 14 0 0 1 0 18M12 3a14 14 0 0 0 0 18" />
            </svg>
          {:else}
            {result.title.slice(0, 1)}
          {/if}
        </span>
        <span class="text">
          <b class:answer={result.kind === "answer"}>{result.title}</b>
          <small>{result.subtitle}</small>
        </span>
      </button>
    </li>
  {/each}
</ul>

<style>
  .jarvis-orb {
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background:
      radial-gradient(circle at 34% 28%, rgb(255 255 255 / 0.85) 0 9%, transparent 30%),
      radial-gradient(circle at 50% 55%, #a5f3fc, #22d3ee 45%, #0e5560);
    box-shadow: 0 0 8px rgb(34 211 238 / 0.6);
  }
  ul {
    margin: 0;
    padding: 6px;
    list-style: none;
    overflow-y: auto;
  }
  button {
    display: flex;
    align-items: center;
    gap: 12px;
    width: 100%;
    padding: 7px 10px;
    border: 0;
    border-radius: 10px;
    color: inherit;
    background: transparent;
    font: inherit;
    text-align: left;
    cursor: default;
  }
  button.selected {
    background: rgba(108, 180, 255, 0.28);
  }
  .icon {
    display: grid;
    place-items: center;
    flex: none;
    width: 30px;
    height: 30px;
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.1);
    font-weight: 600;
  }
  .icon img {
    width: 26px;
    height: 26px;
  }
  .text {
    display: flex;
    flex-direction: column;
    min-width: 0;
  }
  .text b,
  .text small {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .text b {
    font-weight: 500;
  }
  .text b.answer {
    font-size: 18px;
    font-weight: 600;
  }
  .text small {
    opacity: 0.6;
    font-size: 12px;
  }
</style>
