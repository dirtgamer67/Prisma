<script lang="ts">
  // Netz-Symbol: WLAN-Bögen nach Signalstärke, Kabel oder „offline“.
  import type { NetworkState } from "../types";

  let { network, size = 18 }: { network: NetworkState | null; size?: number } = $props();
  // Signal 0–5 → 1–3 helle Bögen (bei unbekanntem Signal alle hell).
  const lit = $derived(network?.signal == null ? 3 : Math.max(1, Math.ceil((network.signal / 5) * 3)));
</script>

<svg width={size} height={size} viewBox="0 0 24 24" fill="none" stroke="currentColor" stroke-width="2" stroke-linecap="round" aria-hidden="true">
  {#if network?.kind === "ethernet"}
    <rect x="5" y="3" width="14" height="10" rx="2" />
    <path d="M12 13v4M7 21h10M12 17v4" />
  {:else if network && network.kind !== "none"}
    <path d="M2.5 9a14 14 0 0 1 19 0" opacity={lit >= 3 ? 1 : 0.3} />
    <path d="M5.5 12.5a9.5 9.5 0 0 1 13 0" opacity={lit >= 2 ? 1 : 0.3} />
    <path d="M8.7 16a5 5 0 0 1 6.6 0" />
    <circle cx="12" cy="19.5" r="1" fill="currentColor" stroke="none" />
  {:else}
    <path d="M2.5 9a14 14 0 0 1 19 0M5.5 12.5a9.5 9.5 0 0 1 13 0" opacity="0.3" />
    <path d="M4 4l16 16" />
  {/if}
  {#if network && network.kind !== "none" && !network.internet}
    <circle cx="19" cy="19" r="3.5" fill="#f5a524" stroke="none" />
  {/if}
</svg>
