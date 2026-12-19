<script lang="ts">
  // Ein/Aus-Knopf unten im Startmenü; klappt die vier Aktionen auf (zweiter Klick zu).
  import * as api from "../api";

  let open = $state(false);
  const actions: { action: api.PowerAction; label: string }[] = [
    { action: "lock", label: "Sperren" },
    { action: "signout", label: "Abmelden" },
    { action: "restart", label: "Neu starten" },
    { action: "shutdown", label: "Herunterfahren" },
  ];

  function run(action: api.PowerAction) {
    open = false;
    api.powerAction(action).catch((err) => api.reportError("Ein/Aus", err));
  }
</script>

<div class="power">
  {#if open}
    <ul>
      {#each actions as item (item.action)}
        <li><button onclick={() => run(item.action)}>{item.label}</button></li>
      {/each}
    </ul>
  {/if}
  <button class="toggle" class:open title="Ein/Aus" aria-label="Ein/Aus" onclick={() => (open = !open)}>
    <svg width="18" height="18" viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
      <path d="M12 3v9" /><path d="M6.3 7.3a8 8 0 1 0 11.4 0" />
    </svg>
  </button>
</div>

<style>
  .power {
    position: relative;
  }
  button {
    border: 0;
    color: inherit;
    font: inherit;
    background: transparent;
    cursor: default;
  }
  .toggle {
    display: grid;
    place-items: center;
    width: 36px;
    height: 36px;
    border-radius: 10px;
  }
  .toggle:hover,
  .toggle.open {
    background: rgba(255, 255, 255, 0.12);
  }
  ul {
    position: absolute;
    right: 0;
    bottom: 42px;
    min-width: 160px;
    margin: 0;
    padding: 6px;
    border-radius: calc(var(--panel-radius) * 0.67);
    list-style: none;
    /* Glas über dem Startmenü: hier kann CSS selbst weichzeichnen. */
    background: var(--window-bg);
    backdrop-filter: blur(22px) saturate(1.5);
    box-shadow: var(--lg-rim);
  }
  ul button {
    width: 100%;
    padding: 8px 10px;
    border-radius: 8px;
    text-align: left;
  }
  ul button:hover {
    background: rgba(255, 255, 255, 0.12);
  }
</style>
