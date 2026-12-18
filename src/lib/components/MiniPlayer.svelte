<script lang="ts">
  // Mini-Player über dem Dock (wie bei Glass Dock), fährt per Klick auf das Musik-Widget aus:
  // Zufall · Zurück · Play/Pause · Weiter · Wiederholen | Cover, Titel, Fortschritt |
  // Songtext früher/später · Songtext an/aus · Musik-Modus an/aus · Einfahren.
  // Zufall/Wiederholen gibt es nur, wenn die Firefox-Erweiterung sie meldet.
  import { onMount } from "svelte";
  import { cubicOut } from "svelte/easing";
  import LyricsOffset from "./LyricsOffset.svelte";
  import * as api from "../api";
  import { formatTime, positionAt } from "../mediaClock";
  import { accentCss, type NowPlaying } from "../nowPlaying.svelte";
  import type { MediaAction } from "../types";
  import type { SettingSwitch } from "../videoSwitch.svelte";

  interface Props {
    now: NowPlaying;
    musicMode: SettingSwitch;
    lyrics: SettingSwitch;
    element?: HTMLDivElement;
    onlayout: () => void;
    onclose: () => void;
  }
  let { now, musicMode, lyrics, element = $bindable(), onlayout, onclose }: Props = $props();

  const showOffset = $derived(lyrics.enabled && now.lines.length > 0);

  /** Aus dem Dock heraus nach oben ausfahren (und wieder hinein). translateX(-50%) hält ihn mittig. */
  function extend(_node: Element, { duration = 220 } = {}) {
    return {
      duration,
      easing: cubicOut,
      css: (t: number) =>
        `opacity: ${Math.min(1, t * 1.6)};` +
        `transform: translateX(-50%) translateY(${(1 - t) * 40}px) scale(${0.94 + 0.06 * t});`,
    };
  }

  const media = $derived(now.media);
  const repeatTitle = { NONE: "Wiederholen aus", ALL: "Alle wiederholen", ONE: "Titel wiederholen" };

  // Fortschritt: CSS-Animation bis zum Liedende (1 Schritt/s), wie im Widget.
  const progress = $derived.by(() => {
    if (!media || media.durationMs === null || media.durationMs <= 0) return null;
    const position = positionAt(media, Date.now()) ?? 0;
    return {
      from: position / media.durationMs,
      remainingS: Math.max(0, (media.durationMs - position) / 1000),
      steps: Math.max(1, Math.ceil((media.durationMs - position) / 1000)),
      key: `${media.positionAtMs}-${media.playing}`,
    };
  });

  // Die Zeitanzeige braucht eine Uhr – aber nur, solange Musik läuft und der Player offen ist.
  let clock = $state(Date.now());
  $effect(() => {
    if (!media?.playing) return;
    const timer = setInterval(() => (clock = Date.now()), 1000);
    return () => clearInterval(timer);
  });
  // --- Spulen: Balken anklicken oder ziehen, beim Loslassen springt die Musik dorthin ---
  const SEEK_STEP_MS = 5000;
  /** Wohin gerade gezogen wird (0..1), null = nicht am Ziehen. */
  let dragFraction = $state<number | null>(null);
  let dragging = false;
  let seekTrack = $state<HTMLDivElement>();

  function fractionAt(event: PointerEvent): number {
    const rect = seekTrack?.getBoundingClientRect();
    if (!rect || rect.width === 0) return 0;
    return Math.min(1, Math.max(0, (event.clientX - rect.left) / rect.width));
  }
  function onSeekDown(event: PointerEvent) {
    if (event.button !== 0 || !media?.durationMs) return;
    dragging = true;
    (event.currentTarget as HTMLElement).setPointerCapture(event.pointerId);
    dragFraction = fractionAt(event);
  }
  function onSeekMove(event: PointerEvent) {
    if (dragging) dragFraction = fractionAt(event);
  }
  function onSeekUp(event: PointerEvent) {
    if (!dragging) return;
    dragging = false;
    const fraction = fractionAt(event);
    dragFraction = fraction; // stehen lassen, bis die neue Position gemeldet wird
    seekTo(fraction * (media?.durationMs ?? 0));
    setTimeout(() => !dragging && (dragFraction = null), 2000); // falls keine Meldung kommt
  }
  function onSeekCancel() {
    dragging = false;
    dragFraction = null;
  }
  function onSeekKey(event: KeyboardEvent) {
    if (!media?.durationMs) return;
    const step = event.key === "ArrowRight" ? SEEK_STEP_MS : event.key === "ArrowLeft" ? -SEEK_STEP_MS : 0;
    if (step === 0) return;
    event.preventDefault();
    seekTo((positionAt(media, Date.now()) ?? 0) + step);
  }
  function seekTo(positionMs: number) {
    const duration = media?.durationMs ?? 0;
    api.mediaSeek(Math.min(Math.max(0, positionMs), duration)).catch((err) => {
      dragFraction = null;
      api.reportError("Spulen", err);
    });
  }
  // Neue Position gemeldet (oder neues Lied) → wieder den echten Fortschritt zeigen.
  $effect(() => {
    void progress?.key;
    void media?.title;
    if (!dragging) dragFraction = null;
  });

  const elapsed = $derived(
    dragFraction !== null && media?.durationMs
      ? formatTime(dragFraction * media.durationMs)
      : media
        ? formatTime(positionAt(media, clock) ?? 0)
        : "0:00",
  );
  const total = $derived(media?.durationMs ? formatTime(media.durationMs) : "");

  function control(action: MediaAction) {
    api.mediaControl(action).catch((err) => api.reportError(`Medien-Aktion ${action}`, err));
  }

  onMount(() => {
    onlayout(); // Rust muss den Player in den klickbaren Bereich aufnehmen
    return () => queueMicrotask(onlayout); // und nach dem Schließen wieder herausnehmen
  });
</script>

{#if media}
  <div
    class="mini"
    bind:this={element}
    style:--accent={accentCss(now.accent)}
    in:extend|global
    out:extend|global={{ duration: 160 }}
    onintroend={onlayout}
  >
    <div class="controls">
      {#if media.shuffle !== null}
        <button
          class="small"
          class:on={media.shuffle}
          title={media.shuffle ? "Zufallsmix an" : "Zufallsmix"}
          aria-label="Zufallsmix"
          onclick={() => control("shuffle")}
        >
          <svg viewBox="0 0 24 24"><path d="M16 4h4v4l-1.4-1.4-3.9 3.9-1.4-1.4 3.9-3.9zM4 5.4 5.4 4 20 18.6 18.6 20zM14.6 13.2l1.4-1.4 2.6 2.6L20 13v4h-4l1.4-1.4z" /></svg>
        </button>
      {/if}
      <button aria-label="Zurück" disabled={!media.canPrevious} onclick={() => control("previous")}>
        <svg viewBox="0 0 24 24"><path d="M6 5h2v14H6zM9.5 12 19 5v14z" /></svg>
      </button>
      <button class="play" aria-label={media.playing ? "Pause" : "Abspielen"} onclick={() => control("toggle")}>
        {#if media.playing}
          <svg viewBox="0 0 24 24"><path d="M7 5h3.5v14H7zM13.5 5H17v14h-3.5z" /></svg>
        {:else}
          <svg viewBox="0 0 24 24"><path d="M8 5v14l11-7z" /></svg>
        {/if}
      </button>
      <button aria-label="Weiter" disabled={!media.canNext} onclick={() => control("next")}>
        <svg viewBox="0 0 24 24"><path d="M16 5h2v14h-2zM5 5l9.5 7L5 19z" /></svg>
      </button>
      {#if media.repeat !== null}
        <button
          class="small repeat"
          class:on={media.repeat !== "NONE"}
          title={repeatTitle[media.repeat]}
          aria-label="Wiederholen umschalten"
          onclick={() => control("repeat")}
        >
          <svg viewBox="0 0 24 24"><path d="M7 7h10v3l4-4-4-4v3H5v6h2zm10 10H7v-3l-4 4 4 4v-3h12v-6h-2z" /></svg>
          {#if media.repeat === "ONE"}<span class="badge">1</span>{/if}
        </button>
      {/if}
    </div>

    <div class="info">
      {#if media.cover}
        <img src={media.cover} alt="" draggable="false" />
      {:else}
        <span class="placeholder">♪</span>
      {/if}
      <div class="text">
        <span class="title">{media.title}</span>
        <span class="artist">{media.artist}</span>
        {#if progress}
          <span class="progress">
            <span class="time">{elapsed}</span>
            <div
              class="seek"
              class:dragging={dragFraction !== null}
              role="slider"
              tabindex="0"
              aria-label="Position im Lied"
              aria-valuemin={0}
              aria-valuemax={Math.round((media.durationMs ?? 0) / 1000)}
              aria-valuenow={Math.round((positionAt(media, clock) ?? 0) / 1000)}
              aria-valuetext={elapsed}
              bind:this={seekTrack}
              onpointerdown={onSeekDown}
              onpointermove={onSeekMove}
              onpointerup={onSeekUp}
              onpointercancel={onSeekCancel}
              onkeydown={onSeekKey}
            >
              <span class="track">
                {#if dragFraction !== null}
                  <span class="fill" style:--from={dragFraction}></span>
                {:else}
                  {#key progress.key}
                    <span
                      class="fill"
                      class:running={media.playing}
                      style:--from={progress.from}
                      style:--remaining="{progress.remainingS}s"
                      style:--steps={progress.steps}
                    ></span>
                  {/key}
                {/if}
              </span>
              {#if dragFraction !== null}
                <span class="thumb" style:left="{dragFraction * 100}%"></span>
              {/if}
            </div>
            <span class="time">{total}</span>
          </span>
        {/if}
      </div>
    </div>

    <div class="extras">
      {#if showOffset}
        <LyricsOffset {now} />
      {/if}
      <button
        class="small"
        class:on={lyrics.enabled}
        title="Songtext {lyrics.enabled ? 'ausblenden' : 'einblenden'}"
        aria-label="Songtext {lyrics.enabled ? 'ausblenden' : 'einblenden'}"
        aria-pressed={lyrics.enabled}
        onclick={lyrics.toggle}
      >
        <svg viewBox="0 0 24 24"><path d="M4 5h16v2H4zm0 4h16v2H4zm0 4h10v2H4zm0 4h7v2H4zm13-4h4v2h-2v4a2 2 0 1 1-2-2z" /></svg>
      </button>
      <button
        class="small"
        class:on={musicMode.enabled}
        title="Musik-Modus {musicMode.enabled ? 'aus' : 'an'}"
        aria-label="Musik-Modus {musicMode.enabled ? 'ausschalten' : 'einschalten'}"
        aria-pressed={musicMode.enabled}
        onclick={musicMode.toggle}
      >
        <svg viewBox="0 0 24 24"><path d="M4 6h10a1.5 1.5 0 0 1 1.5 1.5v9A1.5 1.5 0 0 1 14 18H4a1.5 1.5 0 0 1-1.5-1.5v-9A1.5 1.5 0 0 1 4 6zm13 4.5 4.5-3v9l-4.5-3z" /></svg>
      </button>
      <button class="small" title="Player einfahren" aria-label="Player einfahren" onclick={onclose}>
        <svg viewBox="0 0 24 24"><path d="M6.4 5 12 10.6 17.6 5 19 6.4 13.4 12l5.6 5.6-1.4 1.4-5.6-5.6L6.4 19 5 17.6l5.6-5.6L5 6.4z" /></svg>
      </button>
    </div>
  </div>
{/if}

<style>
  .mini {
    position: fixed;
    left: 50%;
    bottom: 82px;
    display: flex;
    align-items: center;
    gap: 14px;
    width: 720px;
    height: 64px;
    padding: 0 12px;
    box-sizing: border-box;
    border-radius: 18px;
    color: #fff;
    background:
      linear-gradient(100deg, color-mix(in srgb, var(--accent) 30%, transparent), transparent 60%),
      rgba(18, 18, 28, 0.9);
    /* Kein Außenschatten: Windows zeigt nur das Rechteck des Panels (Fensterregion),
       ein Schatten darüber hinaus würde hart abgeschnitten (eckige dunkle Ecken). */
    box-shadow:
      inset 0 0 0 1px rgba(255, 255, 255, 0.16),
      inset 0 1px 0 rgba(255, 255, 255, 0.22),
      inset 0 0 18px color-mix(in srgb, var(--accent) 22%, transparent);
    font-family: "Segoe UI Variable Text", "Segoe UI", sans-serif;
    pointer-events: auto;
    transform: translateX(-50%);
  }
  button {
    position: relative;
    display: grid;
    place-items: center;
    width: 32px;
    height: 32px;
    border: none;
    border-radius: 50%;
    padding: 0;
    background: none;
    color: inherit;
    cursor: pointer;
    transition:
      background 120ms ease,
      color 120ms ease;
  }
  button:hover:not(:disabled) {
    background: rgba(255, 255, 255, 0.14);
  }
  button:disabled {
    opacity: 0.35;
    cursor: default;
  }
  svg {
    width: 20px;
    height: 20px;
    fill: currentColor;
  }
  .small svg {
    width: 17px;
    height: 17px;
  }
  .small {
    color: rgba(255, 255, 255, 0.6);
  }
  .small.on {
    color: color-mix(in srgb, var(--accent) 45%, white);
  }
  /* Punkt unter aktiven Knöpfen – sichtbar, auch wenn die Akzentfarbe weiß ist. */
  .small.on::after {
    content: "";
    position: absolute;
    bottom: 1px;
    left: 50%;
    width: 4px;
    height: 4px;
    margin-left: -2px;
    border-radius: 50%;
    background: currentColor;
  }
  .play {
    width: 40px;
    height: 40px;
    color: #111;
    background: color-mix(in srgb, var(--accent) 35%, white);
    box-shadow: 0 0 14px color-mix(in srgb, var(--accent) 60%, transparent);
  }
  .play:hover:not(:disabled) {
    background: #fff;
  }
  .badge {
    position: absolute;
    right: 3px;
    bottom: 3px;
    font-size: 9px;
    font-weight: 700;
    line-height: 1;
  }
  .controls,
  .extras {
    display: flex;
    align-items: center;
    gap: 2px;
    flex: none;
  }
  .info {
    display: flex;
    flex: 1;
    align-items: center;
    gap: 10px;
    min-width: 0;
  }
  img,
  .placeholder {
    flex: none;
    width: 42px;
    height: 42px;
    border-radius: 8px;
    object-fit: cover;
    box-shadow: 0 0 0 1px rgba(255, 255, 255, 0.16);
  }
  .placeholder {
    display: grid;
    place-items: center;
    font-size: 20px;
    background: rgba(255, 255, 255, 0.12);
  }
  .text {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
    line-height: 1.25;
  }
  .title,
  .artist {
    overflow: hidden;
    white-space: nowrap;
    text-overflow: ellipsis;
  }
  .title {
    font-size: 13px;
    font-weight: 600;
  }
  .artist {
    font-size: 11px;
    opacity: 0.7;
  }
  .progress {
    display: flex;
    align-items: center;
    gap: 6px;
    margin-top: 3px;
  }
  .time {
    font-size: 10px;
    font-variant-numeric: tabular-nums;
    opacity: 0.65;
  }
  /* Großer Treffbereich um den dünnen Balken. */
  .seek {
    position: relative;
    flex: 1;
    display: flex;
    align-items: center;
    height: 14px;
    cursor: pointer;
    outline: none;
    touch-action: none;
  }
  .seek:hover .track,
  .seek.dragging .track,
  .seek:focus-visible .track {
    height: 5px;
  }
  .thumb {
    position: absolute;
    top: 50%;
    width: 12px;
    height: 12px;
    margin: -6px 0 0 -6px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 0 8px color-mix(in srgb, var(--accent) 70%, transparent);
    pointer-events: none;
  }
  .track {
    position: relative;
    flex: 1;
    height: 3px;
    transition: height 120ms ease;
    border-radius: 2px;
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
</style>
