<script lang="ts">
  // Schnellsuche: Apps, Dateien, Rechner, Einheiten, Websuche.
  // Tippen filtert, ↑/↓ wählt, Enter öffnet (bzw. kopiert das Rechenergebnis), Esc oder Klick daneben schließt.
  import { onMount, tick } from "svelte";
  import * as api from "../api";
  import { buildResults, type SearchResult } from "../search/results";
  import type { SearchEntry } from "../types";

  let query = $state("");
  let entries = $state<SearchEntry[]>([]);
  let selected = $state(0);
  let icons = $state<Record<string, string>>({});
  let input: HTMLInputElement;

  const results = $derived(buildResults(query, entries));
  $effect(() => {
    // Neue Suche → wieder das erste Ergebnis wählen
    void query;
    selected = 0;
  });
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

  function load() {
    api
      .searchEntries()
      .then((list) => (entries = list))
      .catch((err) => api.reportError("Suchliste laden", err));
  }

  onMount(() => {
    load();
    input.focus();
    const opened = api.onSearchOpened(async () => {
      query = "";
      load();
      await tick();
      input.focus();
    });
    const onBlur = () => close();
    window.addEventListener("blur", onBlur);
    return () => {
      window.removeEventListener("blur", onBlur);
      opened.then((stop) => stop()).catch((err) => api.reportError("Abmelden", err));
    };
  });

  function close() {
    api.hideSearch().catch((err) => api.reportError("Suche schließen", err));
  }

  async function activate(result: SearchResult | undefined) {
    if (!result) return;
    try {
      if (result.kind === "answer") {
        await navigator.clipboard.writeText(result.copy);
        close();
      } else if (result.kind === "web") {
        await api.searchWeb(result.query);
      } else {
        await api.openSearchResult(result.path);
      }
    } catch (err) {
      api.reportError("Suchergebnis öffnen", err);
    }
  }

  // Gewähltes Ergebnis beim Blättern mit ↑/↓ sichtbar halten.
  let list = $state<HTMLUListElement>();
  $effect(() => {
    list?.children[selected]?.scrollIntoView({ block: "nearest" });
  });

  function onkeydown(event: KeyboardEvent) {
    if (event.key === "Escape") close();
    else if (event.key === "Enter") activate(results[selected]);
    else if (event.key === "ArrowDown" && results.length) selected = (selected + 1) % results.length;
    else if (event.key === "ArrowUp" && results.length) selected = (selected - 1 + results.length) % results.length;
    else return;
    event.preventDefault();
  }
</script>

<!-- Klick auf die durchsichtige Fläche um das Panel schließt die Suche. -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="backdrop" onclick={(e) => e.target === e.currentTarget && close()}>
  <div class="panel">
    <div class="field">
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
        <circle cx="11" cy="11" r="7" /><path d="M20 20l-4-4" />
      </svg>
      <input bind:this={input} bind:value={query} {onkeydown} placeholder="Apps, Dateien, Rechnen, Umrechnen …" spellcheck="false" />
    </div>
    {#if results.length > 0}
      <ul bind:this={list}>
        {#each results as result, i (result.kind + result.title + i)}
          <li>
            <button class:selected={i === selected} onmouseenter={() => (selected = i)} onclick={() => activate(result)}>
              <span class="icon">
                {#if (result.kind === "app" || result.kind === "file") && icons[result.path]}
                  <img src={icons[result.path]} alt="" />
                {:else if result.kind === "answer"}
                  =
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
    {/if}
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    padding: 8px;
    box-sizing: border-box;
  }
  .panel {
    display: flex;
    max-height: 100%;
    flex-direction: column;
    border-radius: 18px;
    color: #fff;
    background: rgba(18, 18, 28, 0.94);
    box-shadow:
      inset 0 0 0 1px rgba(255, 255, 255, 0.16),
      inset 0 1px 0 rgba(255, 255, 255, 0.22);
    font-family: "Segoe UI Variable Text", "Segoe UI", sans-serif;
    overflow: hidden;
  }
  .field {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 18px;
    height: 58px;
    opacity: 0.95;
  }
  input {
    flex: 1;
    border: 0;
    outline: none;
    color: inherit;
    background: transparent;
    font: inherit;
    font-size: 20px;
  }
  input::placeholder {
    color: rgba(255, 255, 255, 0.4);
  }
  ul {
    margin: 0;
    padding: 6px;
    border-top: 1px solid rgba(255, 255, 255, 0.1);
    list-style: none;
    overflow-y: auto;
    scrollbar-width: thin;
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
