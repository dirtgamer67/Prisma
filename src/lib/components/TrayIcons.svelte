<script lang="ts">
  // Tray-Icons im Dock, links neben Netz/Lautstärke: in Windows angeheftete direkt,
  // alle anderen hinter dem Pfeil „^“ (Überlauf-Panel, siehe TrayOverflow).
  import type { TrayState } from "../trayState.svelte";
  import TrayButton from "./TrayButton.svelte";

  let { tray, open, ontoggle }: { tray: TrayState; open: boolean; ontoggle: (centerX: number) => void } = $props();

  const pinned = $derived(tray.items.filter((item) => item.promoted));
  const hidden = $derived(tray.items.length - pinned.length);
</script>

{#if tray.items.length > 0}
  <div class="tray">
    {#if hidden > 0}
      <button
        type="button"
        class="more"
        class:open
        title="Weitere Symbole ({hidden})"
        aria-label="Weitere Symbole anzeigen"
        aria-expanded={open}
        onclick={(event) => {
          const rect = event.currentTarget.getBoundingClientRect();
          ontoggle(rect.left + rect.width / 2);
        }}
      >
        <svg viewBox="0 0 16 16" width="12" height="12" aria-hidden="true">
          <path d="M3.5 10 8 5.5 12.5 10" fill="none" stroke="currentColor" stroke-width="1.6" stroke-linecap="round" stroke-linejoin="round" />
        </svg>
      </button>
    {/if}
    {#each pinned as item (item.id)}
      <TrayButton {tray} {item} />
    {/each}
  </div>
{/if}

<style>
  .tray {
    display: flex;
    align-items: center;
    gap: 2px;
    margin-right: 4px;
  }
  .more {
    display: grid;
    place-items: center;
    width: 22px;
    height: 26px;
    padding: 0;
    border: none;
    border-radius: 6px;
    color: rgba(255, 255, 255, 0.85);
    background: transparent;
    cursor: default;
  }
  .more:hover,
  .more.open {
    background: rgba(255, 255, 255, 0.12);
  }
  .more svg {
    transition: transform 0.18s ease;
  }
  .more.open svg {
    transform: rotate(180deg);
  }
</style>
