<script lang="ts">
  // „Läuft gerade“-Liste im Musik-Modus (MusicScene): laufendes Lied hervorgehoben,
  // die nächsten darunter, nach unten immer blasser. Mit YT Music die echte Warteschlange (Erweiterung),
  // bei anderen Apps (Spotify, Apple Music …) der Verlauf: laufendes Lied + zuletzt gespielte (playHistory.ts).
  import { onMount, untrack } from "svelte";
  import * as api from "$lib/api";
  import { historyItems, recordTrack, type HistoryTrack } from "$lib/playHistory";
  import type { MediaInfo, QueueItem } from "$lib/types";

  let { media }: { media: MediaInfo | null } = $props();
  const EXTENSION = "firefox-extension";
  let queue = $state<QueueItem[]>([]);
  let history = $state<HistoryTrack[]>([]);
  // Jede Medien-Meldung prüfen; recordTrack gibt bei gleichem Lied dieselbe Liste zurück (kein Neuzeichnen).
  $effect(() => {
    const current = media;
    untrack(() => {
      const next = recordTrack(history, current);
      if (next !== history) history = next;
    });
  });
  const fromExtension = $derived(media?.source === EXTENSION && queue.length > 0);
  const items = $derived(fromExtension ? queue : historyItems(history, media));
  const playing = $derived(media?.playing ?? false);

  onMount(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    api
      .onQueueChanged((next) => (queue = next))
      .then((fn) => (disposed ? fn() : (unlisten = fn)))
      .catch((err) => api.reportError("Warteschlange abonnieren", err));
    api
      .getQueue()
      .then((current) => queue.length === 0 && (queue = current))
      .catch((err) => api.reportError("Warteschlange laden", err));
    return () => {
      disposed = true;
      unlisten?.();
    };
  });
</script>

{#if items.length > 0}
  <section class="queue" class:paused={!playing}>
    <h2>{fromExtension ? "Läuft gerade" : "Zuletzt gespielt"}</h2>
    <ol>
      {#each items as item, index (item.videoId)}
        <li class:current={item.current} style:--fade={item.current ? 1 : Math.max(0.3, 0.92 - index * 0.1)}>
          {#if item.thumbnail}
            <img src={item.thumbnail} alt="" referrerpolicy="no-referrer" />
          {:else}
            <span class="placeholder"></span>
          {/if}
          <span class="text">
            <span class="title">{item.title}</span>
            <span class="artist">{item.artist}</span>
          </span>
          {#if item.current}
            <span class="bars" aria-hidden="true"><i></i><i></i><i></i></span>
          {/if}
        </li>
      {/each}
    </ol>
  </section>
{/if}

<style>
  .queue {
    position: absolute;
    top: 33vh;
    left: 4.5vw;
    width: clamp(240px, 17vw, 380px);
    pointer-events: none;
    font-family: "Segoe UI Variable Text", "Segoe UI", "Yu Gothic UI", sans-serif;
    color: #fff;
  }

  h2 {
    margin: 0 0 1vh 0.4vw;
    font-size: 1.9vh;
    font-weight: 700;
    text-shadow: 0 0.2vh 0.8vh rgb(0 0 0 / 0.6);
  }

  ol {
    margin: 0;
    padding: 0;
    list-style: none;
    display: flex;
    flex-direction: column;
    gap: 0.5vh;
  }

  li {
    display: flex;
    align-items: center;
    gap: 0.8vw;
    padding: 0.5vh 0.6vw;
    border-radius: 1.4vh;
    opacity: var(--fade);
    border: 1px solid transparent;
  }

  /* Laufendes Lied: Glas-Karte in der Akzentfarbe mit Leuchten. */
  li.current {
    padding: 0.9vh 0.8vw;
    /* Klares Glas über dem Video (Theme „Musik-Modus“): Unschärfe per CSS, Tönung aus dem Theme. */
    background: color-mix(in srgb, var(--accent) 30%, var(--scene-bg));
    backdrop-filter: var(--scene-filter);
    border-color: color-mix(in srgb, var(--accent) 80%, white);
    box-shadow:
      0 0 2.4vh color-mix(in srgb, var(--accent) 55%, transparent),
      inset 0 0 1.2vh color-mix(in srgb, var(--accent) 30%, transparent);
    transition:
      background 1.2s ease,
      border-color 1.2s ease,
      box-shadow 1.2s ease;
  }

  img,
  .placeholder {
    flex: none;
    width: 4.2vh;
    height: 4.2vh;
    border-radius: 0.8vh;
    object-fit: cover;
    background: rgb(255 255 255 / 0.12);
    box-shadow: 0 0.3vh 1vh rgb(0 0 0 / 0.4);
  }

  li.current img,
  li.current .placeholder {
    width: 5.6vh;
    height: 5.6vh;
  }

  .text {
    min-width: 0;
    flex: 1;
    display: flex;
    flex-direction: column;
    text-shadow: 0 0.15vh 0.6vh rgb(0 0 0 / 0.65);
  }

  .title,
  .artist {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }

  .title {
    font-size: 1.7vh;
    font-weight: 700;
  }

  li.current .title {
    font-size: 1.9vh;
    color: color-mix(in srgb, var(--accent) 45%, white);
  }

  .artist {
    font-size: 1.4vh;
    opacity: 0.8;
  }

  /* Kleine Pegel-Balken beim laufenden Lied: ohne Musik-Pegel eine CSS-Animation. */
  .bars {
    flex: none;
    display: flex;
    align-items: flex-end;
    gap: 0.25vh;
    height: 1.8vh;
  }

  .bars i {
    width: 0.4vh;
    height: 100%;
    border-radius: 0.2vh;
    background: color-mix(in srgb, var(--accent) 60%, white);
    transform-origin: bottom;
    animation: bounce 1s ease-in-out infinite alternate;
  }

  .bars i:nth-child(2) {
    animation-delay: -0.4s;
  }

  .bars i:nth-child(3) {
    animation-delay: -0.7s;
  }

  /* Bei Pause stehen die Balken still (spart Rechenzeit). */
  .paused .bars i {
    animation-play-state: paused;
  }

  /* Mit Musik-Pegeln (Szene hat .live): Balken folgen Bass, Mitten, Höhen statt der Animation. */
  :global(.live) .bars i {
    animation: none;
    transform: scaleY(calc(0.15 + 0.85 * var(--bass, 0)));
    transition: transform 80ms linear;
  }
  :global(.live) .bars i:nth-child(2) {
    transform: scaleY(calc(0.15 + 0.85 * var(--mid, 0)));
  }
  :global(.live) .bars i:nth-child(3) {
    transform: scaleY(calc(0.15 + 0.85 * var(--high, 0)));
  }

  @keyframes bounce {
    from {
      transform: scaleY(0.3);
    }
    to {
      transform: scaleY(1);
    }
  }
</style>
