<script lang="ts">
  // Schnellsuche: Apps, Dateien, Rechner, Einheiten, Websuche.
  // Tippen filtert, ↑/↓ wählt, Enter öffnet (bzw. kopiert das Rechenergebnis), Esc oder Klick daneben schließt.
  import { liquidLight } from "../liquidLight";
  import { glassShape } from "../glassShape";
  import { onMount, tick } from "svelte";
  import * as api from "../api";
  import { activate, step } from "../search/activate";
  import { buildResults } from "../search/results";
  import type { SearchEntry } from "../types";
  import SearchResults from "./SearchResults.svelte";

  let query = $state("");
  let entries = $state<SearchEntry[]>([]);
  let selected = $state(0);
  let input: HTMLInputElement;

  /** Jarvis installiert und im Dock an? Dann gibt es „An Jarvis schicken“. */
  let jarvisOn = $state(false);
  const results = $derived(buildResults(query, entries, jarvisOn));
  $effect(() => {
    // Neue Suche → wieder das erste Ergebnis wählen
    void query;
    selected = 0;
  });

  function load() {
    api
      .searchEntries()
      .then((list) => (entries = list))
      .catch((err) => api.reportError("Suchliste laden", err));
    api
      .jarvisStatus()
      .then((status) => (jarvisOn = status.available))
      .catch((err) => api.reportError("Jarvis-Status", err));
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
    api.hidePopups().catch((err) => api.reportError("Suche schließen", err));
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.key === "Escape") close();
    else if (event.key === "Enter") activate(results[selected]);
    else if (event.key === "ArrowDown") selected = step(selected, results.length, 1);
    else if (event.key === "ArrowUp") selected = step(selected, results.length, -1);
    else return;
    event.preventDefault();
  }
</script>

<!-- Klick auf die durchsichtige Fläche um das Panel schließt die Suche. -->
<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="backdrop" onclick={(e) => e.target === e.currentTarget && close()}>
  <div class="panel lg lg-window" use:glassShape={{ fromTop: true, duration: 620, opened: api.onSearchOpened }} use:liquidLight>
    <div class="field">
      <svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
        <circle cx="11" cy="11" r="7" /><path d="M20 20l-4-4" />
      </svg>
      <input bind:this={input} bind:value={query} {onkeydown} placeholder="Apps, Dateien, Rechnen, Umrechnen …" spellcheck="false" />
    </div>
    {#if results.length > 0}
      <div class="results"><SearchResults {results} bind:selected /></div>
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
    flex-direction: column;
    max-height: 100%;
    position: relative;
    color: #fff;
    /* Glas: Klassen „lg lg-window“ (styles/material.css); Fensterform + Acrylic: window_glass.rs. */
    font-family: "Segoe UI Variable Text", "Segoe UI", sans-serif;
    overflow: hidden;
  }
  .field {
    display: flex;
    align-items: center;
    gap: 12px;
    padding: 0 18px;
    height: 58px;
    flex: none;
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
  .results {
    display: flex;
    min-height: 0;
    border-top: 1px solid rgba(255, 255, 255, 0.1);
  }
</style>
