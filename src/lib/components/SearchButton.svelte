<script lang="ts">
  // Lupe im Dock: öffnet/schließt die Schnellsuche (wie Alt+Leertaste).
  import { reportError, toggleSearch } from "../api";
</script>

<button class="search" aria-label="Suchen" title="Suchen (Alt+Leertaste)" onclick={() => toggleSearch().catch((err) => reportError("Suche öffnen", err))}>
  <svg width="22" height="22" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
    <circle cx="11" cy="11" r="7" /><path d="M20 20l-4-4" />
  </svg>
</button>

<style>
  .search {
    display: grid;
    place-items: center;
    align-self: center;
    width: 40px;
    height: 40px;
    border: 0;
    border-radius: 10px;
    color: var(--text);
    background: transparent;
    filter: drop-shadow(var(--text-shadow));
    cursor: default;
    transition: background 0.15s ease;
  }
  .search:hover {
    background: rgba(255, 255, 255, 0.12);
  }
</style>
