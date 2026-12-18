<script lang="ts">
  // Songtext-Fenster über dem Musik-Widget. Mit Zeitstempeln: aktuelle Zeile
  // hervorgehoben und in der Mitte gehalten. Ohne: ganzer Text zum Scrollen.
  import { onMount } from "svelte";
  import { accentCss, type NowPlaying } from "../nowPlaying.svelte";

  interface Props {
    now: NowPlaying;
    /** Mitte des Widgets (Fenster-Koordinaten) – darüber steht das Fenster. */
    anchorX: number;
    /** Abstand zum unteren Fensterrand (px) – höher, wenn der Mini-Player darunter liegt. */
    bottom?: number;
    element?: HTMLDivElement;
    onlayout: () => void;
    onclose: () => void;
  }
  let { now, anchorX, bottom = 80, element = $bindable(), onlayout, onclose }: Props = $props();

  const WIDTH = 340;
  const MARGIN = 8;
  /** Nach eigenem Scrollen so lange nicht automatisch mitscrollen. */
  const MANUAL_SCROLL_PAUSE_MS = 4000;

  let body = $state<HTMLDivElement>();
  let lineElements = $state<HTMLElement[]>([]);
  let manualUntil = 0;

  const left = $derived(Math.min(Math.max(anchorX - WIDTH / 2, MARGIN), window.innerWidth - WIDTH - MARGIN));
  const media = $derived(now.media);

  // Aktuelle Zeile in die Mitte scrollen.
  $effect(() => {
    const line = lineElements[now.lineIndex];
    if (!body || !line || Date.now() < manualUntil) return;
    body.scrollTo({ top: line.offsetTop - body.clientHeight / 2 + line.offsetHeight / 2, behavior: "smooth" });
  });

  onMount(() => {
    onlayout(); // Rust muss das Fenster in den klickbaren Bereich aufnehmen
    // Ohne aktuelle Zeile (z. B. Pause) beim Öffnen trotzdem an die richtige Stelle.
    const line = lineElements[now.lineIndex];
    if (body && line) body.scrollTop = line.offsetTop - body.clientHeight / 2 + line.offsetHeight / 2;
    // Neues Lied = anderer Text = andere Höhe: den Bereich jedes Mal neu melden,
    // sonst bleibt ein Streifen des alten, größeren Fensters stehen.
    if (!element) return;
    const observer = new ResizeObserver(() => onlayout());
    observer.observe(element);
    return () => observer.disconnect();
  });
</script>

<div
  class="lyrics-panel"
  bind:this={element}
  onanimationend={(event) => event.target === element && onlayout()}
  style:left="{left}px"
  style:width="{WIDTH}px"
  style:bottom="{bottom}px"
  style:max-height="min(320px, calc(100vh - {bottom + 8}px))"
  style:--accent={accentCss(now.accent)}
>
  <header>
    {#if media?.cover}
      <img src={media.cover} alt="" draggable="false" />
    {/if}
    <div class="heading">
      <span class="title">{media?.title ?? "Nichts spielt"}</span>
      <span class="artist">{media?.artist ?? ""}</span>
    </div>
    <button class="close" aria-label="Songtext schließen" onclick={onclose}>×</button>
  </header>

  <div class="body" bind:this={body} onwheel={() => (manualUntil = Date.now() + MANUAL_SCROLL_PAUSE_MS)}>
    {#if now.lines.length > 0}
      <div class="spacer"></div>
      {#each now.lines as line, i (i)}
        <p
          class="line"
          class:active={i === now.lineIndex}
          class:past={i < now.lineIndex}
          bind:this={lineElements[i]}
        >
          {line.text || "♪"}
        </p>
      {/each}
      <div class="spacer"></div>
    {:else if now.lyrics?.plain}
      <p class="plain">{now.lyrics.plain}</p>
    {:else if now.loadingLyrics}
      <p class="hint">Songtext wird gesucht …</p>
    {:else if now.lyrics?.instrumental}
      <p class="hint">♪ Instrumental ♪</p>
    {:else}
      <p class="hint">
        Für dieses Lied gibt es keinen Songtext – weder bei lrclib.net noch bei YouTube Music.
      </p>
    {/if}
  </div>

  {#if now.lyrics}
    <footer>
      Quelle: {now.lyrics.source}{now.lines.length === 0 && now.lyrics.plain ? " · ohne Zeitstempel" : ""}
    </footer>
  {/if}
</div>

<style>
  .lyrics-panel {
    position: fixed;
    display: flex;
    flex-direction: column;
    border-radius: 14px;
    overflow: hidden;
    color: #fff;
    background:
      linear-gradient(180deg, color-mix(in srgb, var(--accent) 28%, transparent), transparent 55%),
      rgba(22, 22, 32, 0.93);
    /* Kein Außenschatten: Windows zeigt nur das Rechteck des Panels (Fensterregion),
       ein Schatten darüber hinaus würde hart abgeschnitten (eckige dunkle Ecken). */
    box-shadow: inset 0 0 0 1px rgba(255, 255, 255, 0.16);
    font-family: "Segoe UI Variable Text", "Segoe UI", sans-serif;
    pointer-events: auto;
    animation: open 160ms ease-out;
  }
  @keyframes open {
    from {
      opacity: 0;
      transform: translateY(8px) scale(0.98);
    }
  }
  header {
    display: flex;
    align-items: center;
    gap: 10px;
    padding: 10px 10px 8px 12px;
  }
  header img {
    width: 36px;
    height: 36px;
    border-radius: 6px;
    object-fit: cover;
  }
  .heading {
    display: flex;
    flex: 1;
    flex-direction: column;
    min-width: 0;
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
  .close {
    width: 26px;
    height: 26px;
    border: none;
    border-radius: 6px;
    background: transparent;
    color: #fff;
    font-size: 18px;
    line-height: 1;
    cursor: pointer;
  }
  .close:hover {
    background: rgba(255, 255, 255, 0.15);
  }
  .body {
    flex: 1;
    overflow-y: auto;
    padding: 0 16px;
    scrollbar-width: thin;
    scrollbar-color: rgba(255, 255, 255, 0.25) transparent;
    /* oben und unten sanft ausblenden */
    mask-image: linear-gradient(transparent, #000 24px, #000 calc(100% - 24px), transparent);
  }
  .spacer {
    height: 90px;
  }
  .line {
    margin: 0;
    padding: 5px 0;
    font-size: 15px;
    font-weight: 600;
    line-height: 1.35;
    opacity: 0.45;
    transform-origin: left center;
    transition:
      opacity 250ms ease,
      transform 250ms ease,
      color 250ms ease;
  }
  .line.past {
    opacity: 0.3;
  }
  .line.active {
    opacity: 1;
    color: color-mix(in srgb, var(--accent) 30%, white);
    transform: scale(1.04);
  }
  .plain {
    margin: 12px 0 16px;
    font-size: 13px;
    line-height: 1.55;
    white-space: pre-wrap;
    opacity: 0.9;
  }
  .hint {
    margin: 24px 0 28px;
    font-size: 13px;
    text-align: center;
    opacity: 0.7;
  }
  footer {
    padding: 6px 12px 8px;
    font-size: 10px;
    opacity: 0.5;
    border-top: 1px solid rgba(255, 255, 255, 0.08);
  }
</style>
