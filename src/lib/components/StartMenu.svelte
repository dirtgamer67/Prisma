<script lang="ts">
  // Glas-Startmenü (Start-Knopf im Dock): Suchfeld, angeheftete Apps, alle Apps A–Z, Ein/Aus.
  // Tippen zeigt dieselben Ergebnisse wie die Schnellsuche. Esc, Klick daneben oder zweiter
  // Klick auf den Start-Knopf schließt es.
  import { liquidLight } from "../liquidLight";
  import { glassShape } from "../glassShape";
  import { onMount, tick } from "svelte";
  import * as api from "../api";
  import { activate, step } from "../search/activate";
  import { buildResults } from "../search/results";
  import { groupByLetter } from "../startMenu";
  import type { PinnedApp, SearchEntry } from "../types";
  import PowerMenu from "./PowerMenu.svelte";
  import SearchResults from "./SearchResults.svelte";

  let query = $state("");
  let entries = $state<SearchEntry[]>([]);
  let pinned = $state<PinnedApp[]>([]);
  let icons = $state<Record<string, string>>({});
  let selected = $state(0);
  let input: HTMLInputElement;
  let body = $state<HTMLDivElement>();

  /** Jarvis installiert und im Dock an? Dann gibt es „An Jarvis schicken“. */
  let jarvisOn = $state(false);
  const results = $derived(buildResults(query, entries, jarvisOn));
  const groups = $derived(groupByLetter(entries.filter((e) => e.kind === "app"), (e) => e.name));
  $effect(() => {
    void query;
    selected = 0;
  });

  function icon(path: string) {
    if (path in icons) return;
    icons[path] = ""; // nur einmal anfragen
    api
      .getIcon(path)
      .then((url) => (icons[path] = url))
      .catch(() => {}); // kein Icon → Anfangsbuchstabe (Fehler steht im Rust-Log)
  }
  $effect(() => {
    for (const app of pinned) icon(app.path);
    for (const group of groups) for (const app of group.items) icon(app.path);
  });

  function load() {
    api
      .searchEntries()
      .then((list) => (entries = list))
      .catch((err) => api.reportError("App-Liste laden", err));
    api
      .jarvisStatus()
      .then((status) => (jarvisOn = status.available))
      .catch((err) => api.reportError("Jarvis-Status", err));
    api
      .getDockState()
      .then((state) => (pinned = state.pinned))
      .catch((err) => api.reportError("Angeheftete Apps laden", err));
  }

  onMount(() => {
    load();
    input.focus();
    const opened = api.onStartOpened(async () => {
      query = "";
      load();
      await tick();
      body?.scrollTo({ top: 0 });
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
    api.hidePopups().catch((err) => api.reportError("Startmenü schließen", err));
  }

  function openPinned(app: PinnedApp) {
    // Läuft die App schon, kommt ihr Fenster nach vorn – sonst startet sie.
    api
      .activateApp(app.path)
      .then(close)
      .catch((err) => api.reportError(`${app.name} öffnen`, err));
  }

  function openApp(path: string) {
    api.openSearchResult(path).catch((err) => api.reportError("App starten", err));
  }

  function onkeydown(event: KeyboardEvent) {
    if (event.key === "Escape") close();
    else if (event.key === "Enter" && query.trim()) activate(results[selected]);
    else if (event.key === "ArrowDown") selected = step(selected, results.length, 1);
    else if (event.key === "ArrowUp") selected = step(selected, results.length, -1);
    else return;
    event.preventDefault();
  }
</script>

<!-- svelte-ignore a11y_click_events_have_key_events, a11y_no_static_element_interactions -->
<div class="backdrop" onclick={(e) => e.target === e.currentTarget && close()}>
  <div class="menu lg lg-window" use:glassShape={{ anchor: 28, duration: 720, opened: api.onStartOpened }} use:liquidLight>
    <div class="field">
      <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
        <circle cx="11" cy="11" r="7" /><path d="M20 20l-4-4" />
      </svg>
      <input bind:this={input} bind:value={query} {onkeydown} placeholder="Apps, Dateien, Rechnen …" spellcheck="false" />
    </div>

    <div class="body" bind:this={body}>
      {#if query.trim()}
        <SearchResults {results} bind:selected />
      {:else}
        {#if pinned.length > 0}
          <h3>Angeheftet</h3>
          <div class="grid">
            {#each pinned as app (app.path)}
              <button class="tile" title={app.name} onclick={() => openPinned(app)}>
                {#if icons[app.path]}<img src={icons[app.path]} alt="" />{:else}<span class="letter big">{app.name.slice(0, 1)}</span>{/if}
                <span class="label">{app.name}</span>
              </button>
            {/each}
          </div>
        {/if}
        <h3>Alle Apps</h3>
        {#each groups as group (group.letter)}
          <div class="letter-head">{group.letter}</div>
          {#each group.items as app (app.path)}
            <button class="row" onclick={() => openApp(app.path)}>
              {#if icons[app.path]}<img src={icons[app.path]} alt="" />{:else}<span class="letter">{app.name.slice(0, 1)}</span>{/if}
              <span class="label">{app.name}</span>
            </button>
          {/each}
        {/each}
      {/if}
    </div>

    <div class="footer">
      <span class="brand">Prisma</span>
      <button
        type="button"
        class="gear"
        title="Prisma-Einstellungen"
        aria-label="Prisma-Einstellungen"
        onclick={() => api.openSettingsWindow().catch((err) => api.reportError("Einstellungen öffnen", err))}
      >
        <svg viewBox="0 0 24 24" width="16" height="16" aria-hidden="true"><path fill="none" stroke="currentColor" stroke-width="1.6" d="M12 15.5a3.5 3.5 0 1 0 0-7 3.5 3.5 0 0 0 0 7Z"/><path fill="none" stroke="currentColor" stroke-width="1.6" stroke-linejoin="round" d="m19.4 13.5.1-1.5-.1-1.5 2-1.6-2-3.4-2.4.9a7.6 7.6 0 0 0-2.6-1.5L14 2.4h-4l-.4 2.5A7.6 7.6 0 0 0 7 6.4l-2.4-.9-2 3.4 2 1.6-.1 1.5.1 1.5-2 1.6 2 3.4 2.4-.9c.8.7 1.6 1.1 2.6 1.5l.4 2.5h4l.4-2.5c1-.4 1.8-.8 2.6-1.5l2.4.9 2-3.4-2-1.6Z"/></svg>
      </button>
      <PowerMenu />
    </div>
  </div>
</div>

<style>
  .backdrop {
    position: fixed;
    inset: 0;
    padding: 48px 8px 8px; /* oben Luft: die Blase schwingt beim Öffnen kurz höher (glassShape.ts) */
    box-sizing: border-box;
  }
  .menu {
    display: flex;
    flex-direction: column;
    height: 100%;
    position: relative;
    color: #fff;
    /* Glas: Klassen „lg lg-window“ (styles/material.css); Fensterform + Acrylic: window_glass.rs. */
    font-family: "Segoe UI Variable Text", "Segoe UI", sans-serif;
    font-size: 13px;
    overflow: hidden;
  }
  .field {
    display: flex;
    flex: none;
    align-items: center;
    gap: 10px;
    margin: 14px 14px 6px;
    padding: 0 14px;
    height: 40px;
    border-radius: 20px;
    background: rgba(255, 255, 255, 0.08);
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.1);
  }
  input {
    flex: 1;
    border: 0;
    outline: none;
    color: inherit;
    background: transparent;
    font: inherit;
    font-size: 15px;
  }
  input::placeholder {
    color: rgba(255, 255, 255, 0.4);
  }
  .body {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-height: 0;
    padding: 0 14px 10px;
    overflow-y: auto;
  }
  h3 {
    margin: 12px 6px 6px;
    font-size: 13px;
    font-weight: 600;
    opacity: 0.85;
  }
  button {
    border: 0;
    color: inherit;
    font: inherit;
    background: transparent;
    cursor: default;
  }
  .grid {
    display: grid;
    grid-template-columns: repeat(6, 1fr);
    gap: 4px;
  }
  .tile {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    min-width: 0;
    padding: 10px 4px 8px;
    border-radius: 10px;
  }
  .tile img {
    width: 34px;
    height: 34px;
  }
  .tile .label {
    max-width: 100%;
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
    font-size: 12px;
  }
  .tile:hover,
  .row:hover {
    background: rgba(255, 255, 255, 0.1);
  }
  .letter-head {
    margin: 8px 8px 2px;
    font-size: 12px;
    font-weight: 600;
    opacity: 0.55;
  }
  .row {
    display: flex;
    flex: none;
    align-items: center;
    gap: 12px;
    padding: 6px 8px;
    border-radius: 8px;
    text-align: left;
  }
  .row img {
    width: 24px;
    height: 24px;
  }
  .row .label {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .letter {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border-radius: 6px;
    background: rgba(255, 255, 255, 0.14);
    font-weight: 600;
  }
  .letter.big {
    width: 34px;
    height: 34px;
    font-size: 16px;
  }
  .gear {
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    margin-left: auto;
    border: 0;
    border-radius: 8px;
    color: inherit;
    background: transparent;
  }
  .gear:hover {
    background: rgba(255, 255, 255, 0.12);
  }
  .footer {
    display: flex;
    flex: none;
    align-items: center;
    justify-content: space-between;
    padding: 8px 14px;
    border-top: 1px solid rgba(255, 255, 255, 0.1);
    background: rgba(255, 255, 255, 0.03);
  }
  .brand {
    font-weight: 600;
    opacity: 0.8;
  }
</style>
