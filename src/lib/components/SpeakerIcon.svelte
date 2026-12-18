<script lang="ts">
  // Lautsprecher-Symbol: 0–2 Schallwellen nach Lautstärke, durchgestrichen wenn stumm.
  let { volume, muted, size = 18 }: { volume: number; muted: boolean; size?: number } = $props();
</script>

<svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
  <path d="M4 9h3.5L12 5v14l-4.5-4H4z" fill="currentColor" stroke-width="1.5" />
  {#if muted || volume <= 0}
    <path d="M16 9.5l5 5M21 9.5l-5 5" />
  {:else}
    <path d="M15.5 9.5a3.5 3.5 0 0 1 0 5" />
    {#if volume > 0.5}<path d="M18 7a7 7 0 0 1 0 10" />{/if}
  {/if}
</svg>
