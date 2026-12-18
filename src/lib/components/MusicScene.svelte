<script lang="ts">
  // Musik-Modus hinter den Desktop-Icons (Fenster `video`, siehe src-tauri/src/wallpaper.rs):
  // Musikvideo oder – ohne Video / bei Pause – das Cover groß und verschwommen,
  // Leuchtrand in der Akzentfarbe, große Uhr und die gerade gesungene Songtext-Zeile.
  // An/aus mit dem Knopf im Musik-Widget (settings.json "musicVideo").
  import { onMount } from "svelte";
  import { fade, fly } from "svelte/transition";
  import * as api from "$lib/api";
  import { accentCss, createNowPlaying } from "$lib/nowPlaying.svelte";
  import { createVideoSwitch } from "$lib/videoSwitch.svelte";
  import MusicVideo from "./MusicVideo.svelte";
  import SceneClock from "./SceneClock.svelte";
  import SceneQueue from "./SceneQueue.svelte";

  const now = createNowPlaying();
  const musicMode = createVideoSwitch();
  let gameMode = $state(false);
  let videoShowing = $state(false);

  const media = $derived(now.media);
  const active = $derived(musicMode.enabled && !gameMode && media !== null);
  const videoId = $derived(active ? (media?.musicVideoId ?? null) : null);
  const accent = $derived(accentCss(now.accent));
  const line = $derived(now.lineIndex >= 0 ? (now.lines[now.lineIndex]?.text ?? "") : "");

  // Fenster nur zeigen, solange der Musik-Modus etwas zu zeigen hat
  // (Rust legt es dabei jedes Mal wieder unter die Icons).
  let shown = false;
  $effect(() => {
    const show = active;
    if (show === shown) return;
    shown = show;
    api.setVideoVisible(show).catch((err) => api.reportError("Musik-Modus zeigen/verstecken", err));
  });

  onMount(() => {
    const subscription = api.onGameMode((on) => (gameMode = on));
    return () => {
      subscription.then((stop) => stop()).catch((err) => api.reportError("Abmelden", err));
    };
  });
</script>

<div class="scene" style:--accent={accent}>
  {#if media?.cover}
    {#key media.cover}
      <img class="cover" src={media.cover} alt="" transition:fade={{ duration: 900 }} />
    {/key}
  {/if}

  <MusicVideo {media} {videoId} onshowing={(showing) => (videoShowing = showing)} />

  <div class="shade" class:video={videoShowing}></div>
  <div class="glow"></div>

  <SceneClock />
  <SceneQueue playing={media?.playing ?? false} />

  <div class="lyric-area">
    {#key line}
      {#if line}
        <p class="lyric" in:fly={{ y: 30, duration: 450 }} out:fade={{ duration: 200 }}>{line}</p>
      {/if}
    {/key}
  </div>
</div>

<style>
  .scene {
    position: fixed;
    inset: 0;
    overflow: hidden;
    background: #0a0710;
    user-select: none;
  }

  /* Cover größer als der Bildschirm, damit die Unschärfe keine hellen Ränder hat. */
  .cover {
    position: absolute;
    inset: -8%;
    width: 116%;
    height: 116%;
    object-fit: cover;
    filter: blur(4vmin) saturate(1.35) brightness(0.8);
  }

  /* Abdunkeln zum Rand hin, damit Uhr und Text lesbar bleiben. */
  .shade {
    position: absolute;
    inset: 0;
    background: radial-gradient(ellipse at center, rgb(0 0 0 / 0.1), rgb(0 0 0 / 0.5));
    transition: opacity 0.6s ease;
  }

  .shade.video {
    opacity: 0.45;
  }

  /* Leuchtrand: weicher Schein von außen nach innen in der Akzentfarbe. */
  .glow {
    position: absolute;
    inset: 0;
    pointer-events: none;
    box-shadow:
      inset 0 0 1.6vmin 0.7vmin color-mix(in srgb, var(--accent) 70%, white),
      inset 0 0 7vmin 2.5vmin color-mix(in srgb, var(--accent) 95%, transparent),
      inset 0 0 22vmin 6vmin color-mix(in srgb, var(--accent) 50%, transparent);
    transition: box-shadow 1.2s ease;
  }

  .lyric-area {
    position: absolute;
    top: 54%;
    left: 50%;
    width: min(72vw, 1500px);
    transform: translate(-50%, -50%);
    display: grid;
    place-items: center;
    pointer-events: none;
  }

  /* Alte und neue Zeile liegen beim Wechsel übereinander (gleiche Rasterzelle). */
  .lyric {
    grid-area: 1 / 1;
    margin: 0;
    text-align: center;
    text-wrap: balance;
    font:
      800 6.6vh / 1.15 "Segoe UI Variable Display",
      "Segoe UI",
      "Yu Gothic UI",
      Meiryo,
      sans-serif;
    color: #fff;
    text-shadow:
      0 0.35vh 0 color-mix(in srgb, var(--accent) 55%, black),
      0 0 3vh rgb(0 0 0 / 0.6);
  }
</style>
