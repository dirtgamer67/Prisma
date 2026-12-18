<script lang="ts">
  // Musik-Widget im Dock: Cover (Play/Pause), Titel, Songtext-Zeile, Steuerung, Fortschritt.
  // Den Stand liefert nowPlaying.svelte.ts; ein Klick auf den Text fährt den Mini-Player aus/ein.
  // Der Fortschrittsbalken läuft als CSS-Animation bis zum Liedende – kein Timer nötig.
  import * as api from "../api";
  import { positionAt } from "../mediaClock";
  import { accentCss, type NowPlaying } from "../nowPlaying.svelte";
  import type { MediaAction } from "../types";
  import { createVideoSwitch } from "../videoSwitch.svelte";

  interface Props {
    now: NowPlaying;
    miniOpen: boolean;
    /** Songtext-Knopf im Mini-Player: aus → hier steht der Interpret statt der Zeile. */
    showLyrics: boolean;
    ontoggleplayer: () => void;
  }
  let { now, miniOpen, showLyrics, ontoggleplayer }: Props = $props();

  const media = $derived(now.media);
  const video = createVideoSwitch();
  const lyric = $derived(showLyrics && now.lineIndex >= 0 ? now.lines[now.lineIndex]?.text || "♪" : null);

  // Fortschritt: Startpunkt und Restzeit für die CSS-Animation.
  const progress = $derived.by(() => {
    if (!media || media.durationMs === null || media.durationMs <= 0) return null;
    const position = positionAt(media, Date.now()) ?? 0;
    return {
      from: position / media.durationMs,
      remainingS: Math.max(0, (media.durationMs - position) / 1000),
      // Nur einmal pro Sekunde weiterspringen – spart Rechenzeit, sieht man bei 132 px nicht.
      steps: Math.max(1, Math.ceil((media.durationMs - position) / 1000)),
      key: `${media.positionAtMs}-${media.playing}`,
    };
  });

  function control(action: MediaAction) {
    api.mediaControl(action).catch((err) => api.reportError(`Medien-Aktion ${action}`, err));
  }
</script>

{#if media}
  <div class="media" style:--accent={accentCss(now.accent)}>
    <button class="cover" aria-label={media.playing ? "Pause" : "Abspielen"} onclick={() => control("toggle")}>
      {#if media.cover}
        <img src={media.cover} alt="" draggable="false" />
      {:else}
        <span class="placeholder">♪</span>
      {/if}
      <span class="overlay">
        {#if media.playing}
          <svg viewBox="0 0 24 24"><path d="M7 5h3.5v14H7zM13.5 5H17v14h-3.5z" /></svg>
        {:else}
          <svg viewBox="0 0 24 24"><path d="M8 5v14l11-7z" /></svg>
        {/if}
      </span>
    </button>
    <button
      class="text"
      class:open={miniOpen}
      title="Player {miniOpen ? 'einfahren' : 'ausfahren'} – {media.title} · {media.artist}"
      aria-expanded={miniOpen}
      onclick={ontoggleplayer}
    >
      <span class="title">{media.title}</span>
      {#key lyric ?? ""}
        <span class="subtitle" class:lyric={lyric !== null}>{lyric ?? media.artist}</span>
      {/key}
      {#if progress}
        <span class="track">
          {#key progress.key}
            <span
              class="fill"
              class:running={media.playing}
              style:--from={progress.from}
              style:--remaining="{progress.remainingS}s"
              style:--steps={progress.steps}
            ></span>
          {/key}
        </span>
      {/if}
    </button>
    <div class="controls">
      <button aria-label="Zurück" disabled={!media.canPrevious} onclick={() => control("previous")}>
        <svg viewBox="0 0 24 24"><path d="M6 5h2v14H6zM9.5 12 19 5v14z" /></svg>
      </button>
      <button aria-label="Weiter" disabled={!media.canNext} onclick={() => control("next")}>
        <svg viewBox="0 0 24 24"><path d="M16 5h2v14h-2zM5 5l9.5 7L5 19z" /></svg>
      </button>
      <!-- Musik-Modus auf dem Desktop: Video (falls gefunden) oder Cover, Uhr, Songtext. -->
      <button
        class="video"
        class:on={video.enabled}
        aria-label={video.enabled ? "Musik-Modus ausschalten" : "Musik-Modus einschalten"}
        title={video.enabled
          ? "Musik-Modus aus"
          : media.musicVideoId
            ? "Musik-Modus mit Musikvideo an"
            : "Musik-Modus an (kein Musikvideo gefunden)"}
        onclick={video.toggle}
      >
        <svg viewBox="0 0 24 24">
          <path d="M4 6h10a1.5 1.5 0 0 1 1.5 1.5v9A1.5 1.5 0 0 1 14 18H4a1.5 1.5 0 0 1-1.5-1.5v-9A1.5 1.5 0 0 1 4 6zm13 4.5 4.5-3v9l-4.5-3z" />
          {#if !video.enabled}<path class="slash" d="M3 3l18 18" />{/if}
        </svg>
      </button>
    </div>
  </div>
{/if}

<style>
  .media {
    display: flex;
    align-items: center;
    gap: 8px;
    height: 100%;
    padding: 0 6px 0 4px;
    color: var(--text);
    text-shadow: var(--text-shadow);
  }
  button {
    border: none;
    padding: 0;
    background: none;
    color: inherit;
    cursor: pointer;
  }
  .cover {
    position: relative;
    flex: none;
    width: 40px;
    height: 40px;
    border-radius: 7px;
    overflow: hidden;
    box-shadow:
      0 0 0 1px rgba(255, 255, 255, 0.18),
      0 2px 10px color-mix(in srgb, var(--accent) 55%, transparent);
  }
  .cover img {
    width: 100%;
    height: 100%;
    object-fit: cover;
    display: block;
  }
  .placeholder {
    display: grid;
    place-items: center;
    width: 100%;
    height: 100%;
    font-size: 20px;
    background: rgba(255, 255, 255, 0.12);
  }
  .overlay {
    position: absolute;
    inset: 0;
    display: grid;
    place-items: center;
    background: rgba(0, 0, 0, 0.35);
    opacity: 0;
    transition: opacity 120ms ease;
  }
  .cover:hover .overlay {
    opacity: 1;
  }
  svg {
    width: 18px;
    height: 18px;
    fill: currentColor;
  }
  .text {
    display: flex;
    flex-direction: column;
    justify-content: center;
    gap: 1px;
    width: 132px;
    min-width: 0;
    padding: 4px 6px;
    margin: 0 -6px;
    border-radius: 6px;
    line-height: 1.2;
    text-align: left;
    font: inherit;
    text-shadow: inherit;
    transition: background 120ms ease;
  }
  .text:hover,
  .text.open {
    background: rgba(255, 255, 255, 0.12);
  }
  .title,
  .subtitle {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .title {
    font-size: 13px;
    font-weight: 600;
  }
  .subtitle {
    font-size: 11px;
    opacity: 0.8;
  }
  .subtitle.lyric {
    opacity: 1;
    color: color-mix(in srgb, var(--accent) 35%, white);
    animation: lyric-in 220ms ease-out;
  }
  @keyframes lyric-in {
    from {
      opacity: 0;
      transform: translateY(4px);
    }
  }
  .track {
    position: relative;
    height: 2px;
    margin-top: 3px;
    border-radius: 1px;
    background: rgba(255, 255, 255, 0.2);
    overflow: hidden;
  }
  .fill {
    position: absolute;
    inset: 0;
    background: var(--accent);
    transform-origin: left center;
    transform: scaleX(var(--from));
  }
  .fill.running {
    animation: grow var(--remaining) steps(var(--steps)) forwards;
  }
  @keyframes grow {
    from {
      transform: scaleX(var(--from));
    }
    to {
      transform: scaleX(1);
    }
  }
  .controls {
    display: flex;
    gap: 2px;
    opacity: 0;
    transition: opacity 120ms ease;
  }
  .media:hover .controls {
    opacity: 1;
  }
  .controls button {
    display: grid;
    place-items: center;
    width: 24px;
    height: 24px;
    border-radius: 6px;
  }
  .controls button:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.15);
  }
  /* Video-Knopf: an = Akzentfarbe, aus = durchgestrichen und blasser. */
  .controls .video.on:not(:disabled) {
    color: var(--accent, #fff);
  }
  .controls .video:not(.on) svg {
    opacity: 0.7;
  }
  .slash {
    fill: none;
    stroke: currentColor;
    stroke-width: 2.2;
    stroke-linecap: round;
  }
  .controls button:disabled {
    opacity: 0.35;
    cursor: default;
  }
</style>
