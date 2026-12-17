<script lang="ts">
  // Musik-Widget im Dock: Cover, Titel, Interpret, Steuerung und Fortschritt.
  // Der Fortschrittsbalken läuft als CSS-Animation bis zum Liedende – kein Timer nötig.
  import { onMount } from "svelte";
  import * as api from "../api";
  import { accentFromImage, type Rgb } from "../coverColor";
  import { lineAt, msUntilNext, parseLrc, type LyricLine } from "../lyrics";
  import { positionAt } from "../mediaClock";
  import type { MediaAction, MediaInfo } from "../types";

  let media = $state<MediaInfo | null>(null);
  let accent = $state<Rgb | null>(null);

  onMount(() => {
    let disposed = false;
    let unlisten: (() => void) | undefined;
    const apply = (next: MediaInfo | null) => (media = next);
    api
      .onMediaChanged(apply)
      .then((fn) => (disposed ? fn() : (unlisten = fn)))
      .catch((err) => api.reportError("Medien-Ereignis abonnieren", err));
    api
      .getMedia()
      .then((current) => media === null && apply(current))
      .catch((err) => api.reportError("Medien-Stand laden", err));
    return () => {
      disposed = true;
      unlisten?.();
    };
  });

  // Akzentfarbe nur neu berechnen, wenn sich das Cover ändert.
  let lastCover: string | null = null;
  $effect(() => {
    const cover = media?.cover ?? null;
    if (cover === lastCover) return;
    lastCover = cover;
    if (!cover) {
      accent = null;
      return;
    }
    accentFromImage(cover)
      .then((color) => cover === lastCover && (accent = color))
      .catch((err) => api.reportError("Cover-Farbe", err));
  });

  // Songtext laden, sobald ein neuer Titel läuft.
  let lyricLines = $state<LyricLine[]>([]);
  let lyricIndex = $state(-1);
  let trackKey: string | null = null;
  $effect(() => {
    const current = media;
    const key = current ? `${current.artist}\u001f${current.title}` : null;
    if (key === trackKey) return;
    trackKey = key;
    lyricLines = [];
    if (!current) return;
    api
      .getLyrics(current)
      .then((lyrics) => trackKey === key && (lyricLines = lyrics?.synced ? parseLrc(lyrics.synced) : []))
      .catch((err) => api.reportError("Songtext laden", err));
  });

  // Zeile weiterschalten: ein Timer genau bis zum nächsten Zeitstempel, kein Polling.
  $effect(() => {
    const current = media;
    const lines = lyricLines;
    let timer: ReturnType<typeof setTimeout> | undefined;
    const tick = () => {
      const position = current ? positionAt(current, Date.now()) : null;
      if (!current || position === null || lines.length === 0) {
        lyricIndex = -1;
        return;
      }
      lyricIndex = lineAt(lines, position);
      const wait = current.playing ? msUntilNext(lines, position) : null;
      if (wait !== null) timer = setTimeout(tick, wait + 20);
    };
    tick();
    return () => clearTimeout(timer);
  });
  const lyric = $derived(lyricIndex >= 0 ? lyricLines[lyricIndex]?.text || "♪" : null);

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

  const accentCss = $derived(accent ? `rgb(${accent.r} ${accent.g} ${accent.b})` : "rgba(255, 255, 255, 0.85)");
</script>

{#if media}
  <div class="media" style:--accent={accentCss} title="{media.title} – {media.artist}">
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
    <div class="text">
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
    </div>
    <div class="controls">
      <button aria-label="Zurück" disabled={!media.canPrevious} onclick={() => control("previous")}>
        <svg viewBox="0 0 24 24"><path d="M6 5h2v14H6zM9.5 12 19 5v14z" /></svg>
      </button>
      <button aria-label="Weiter" disabled={!media.canNext} onclick={() => control("next")}>
        <svg viewBox="0 0 24 24"><path d="M16 5h2v14h-2zM5 5l9.5 7L5 19z" /></svg>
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
    line-height: 1.2;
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
  .controls button:disabled {
    opacity: 0.35;
    cursor: default;
  }
</style>
