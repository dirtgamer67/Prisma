<script lang="ts">
  // Zwei Musikvideo-Player in festen Plätzen (Regeln in videoSlots.ts): einer spielt
  // sichtbar, der andere startet ~5 s vor Liedende unsichtbar das Video des nächsten
  // Lieds. Beim Wechsel ist YouTubes Titel-Einblendung dann schon vorbei – das Video
  // erscheint sofort statt erst nach ~3 s.
  import { untrack } from "svelte";
  import { positionAt } from "$lib/mediaClock";
  import type { MediaInfo } from "$lib/types";
  import { EMPTY_PLAN, planSlots, preloadDelay } from "$lib/videoSlots";
  import MusicVideo from "./MusicVideo.svelte";

  interface Props {
    media: MediaInfo | null;
    /** Video des laufenden Lieds (null = keins). */
    videoId: string | null;
    /** Video des nächsten Lieds (null = keins oder unbekannt). */
    nextVideoId: string | null;
    onshowing: (showing: boolean) => void;
  }
  let { media, videoId, nextVideoId, onshowing }: Props = $props();

  /** Für dieses Lied ist das Vorladen fällig (ein Wert pro Lied, wird nie zurückgesetzt). */
  let preloadFor = $state<string | null>(null);
  let plan = $state(EMPTY_PLAN);

  // Zeitpunkt fürs Vorladen: Liedlänge minus Vorlauf. Neu gerechnet bei jeder Meldung.
  $effect(() => {
    const m = media;
    const id = videoId;
    if (!m?.playing || !id || !nextVideoId || untrack(() => preloadFor) === id) return;
    const delay = preloadDelay(positionAt(m, Date.now()), m.durationMs);
    if (delay === null) return;
    const timer = setTimeout(() => (preloadFor = id), delay);
    return () => clearTimeout(timer);
  });

  $effect(() => {
    const preload = preloadFor !== null && preloadFor === videoId ? nextVideoId : null;
    const previous = untrack(() => plan);
    const next = planSlots(previous, videoId, preload);
    if (next.active !== previous.active) onshowing(false); // neuer Platz meldet selbst, wenn er sichtbar ist
    if (next.active !== previous.active || next.slots[0] !== previous.slots[0] || next.slots[1] !== previous.slots[1]) {
      plan = next;
    }
  });
</script>

{#each [0, 1] as slot (slot)}
  <MusicVideo
    {media}
    videoId={plan.slots[slot]}
    standby={plan.active !== slot}
    onshowing={(showing) => plan.active === slot && onshowing(showing)}
  />
{/each}
