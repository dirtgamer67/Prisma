<script lang="ts">
  import { shapeLevel } from "../dockPulse";
  // Musik-Modus hinter den Desktop-Icons (Fenster `video`, siehe src-tauri/src/wallpaper.rs):
  // Musikvideo oder – ohne Video / bei Pause – das Cover groß und verschwommen,
  // Leuchtrand in der Akzentfarbe, große Uhr und die gerade gesungene Songtext-Zeile.
  // An/aus mit dem Knopf im Musik-Widget (settings.json "musicVideo"); beim Einschalten
  // spielt eine kurze Start-Animation (sceneIntro.ts). Songtext an/aus: "showLyrics".
  import { onMount, untrack } from "svelte";
  import { fade } from "svelte/transition";
  import * as api from "$lib/api";
  import { readable } from "$lib/coverColor";
  import { accentCss, createNowPlaying } from "$lib/nowPlaying.svelte";
  import { playSceneIntro, playSceneOutro, type IntroLayers } from "$lib/sceneIntro";
  import { createLyricsSwitch, createVideoSwitch } from "$lib/videoSwitch.svelte";
  import { findMusicVideos } from "$lib/musicVideoLookup";
  import { firstWorking, videoFailed } from "$lib/videoFailures.svelte";
  import SceneVideos from "./SceneVideos.svelte";
  import SceneClock from "./SceneClock.svelte";
  import SceneLyrics from "./SceneLyrics.svelte";
  import SceneQueue from "./SceneQueue.svelte";

  const now = createNowPlaying();
  const musicMode = createVideoSwitch();
  const lyrics = createLyricsSwitch();
  const layers: Partial<IntroLayers> = $state({});
  let gameMode = $state(false);
  let videoShowing = $state(false);

  const media = $derived(now.media);
  const active = $derived(musicMode.enabled && !gameMode && media !== null);
  /** Fenster sichtbar – bleibt während der Schluss-Animation noch an, damit Video/Cover mit ausblenden. */
  let visible = $state(false);
  // Musik aus anderen Apps (Spotify, Apple Music …): Video selbst suchen. YT Music liefert es über die Erweiterung –
  // nur wenn YouTube deren Video nicht einbetten lässt (Fehler 150), sucht der Musik-Modus selbst Ersatz.
  const EXTENSION = "firefox-extension";
  const trackKey = $derived(media ? `${media.artist}\u0000${media.title}` : "");
  const givenVideo = $derived(media?.musicVideoId && !videoFailed(media.musicVideoId) ? media.musicVideoId : null);
  const needsSearch = $derived(!!media && !givenVideo && (media.source !== EXTENSION || !!media.musicVideoId));
  let found = $state<{ key: string; ids: string[] } | null>(null);
  let searching = ""; // Lied, dessen Suche gerade läuft (Medien-Meldungen kommen oft – nicht doppelt suchen)
  $effect(() => {
    if (!visible || !media || !needsSearch) return;
    const key = trackKey;
    if (found?.key === key || searching === key) return;
    searching = key;
    const track = { title: media.title, artist: media.artist, durationMs: media.durationMs };
    findMusicVideos(track, api.searchMusicVideos)
      .then((ids) => {
        found = { key, ids };
        if (ids.length === 0) api.logInfo(`Kein passendes Musikvideo für „${track.artist} – ${track.title}“ gefunden`);
      })
      .catch((err) => api.reportError("Musikvideo suchen", err))
      .finally(() => searching === key && (searching = ""));
  });
  // Nach einem Einbett-Fehler rechnet firstWorking neu und nimmt das nächste passende Video.
  const ownVideo = $derived(needsSearch && found?.key === trackKey ? firstWorking(found.ids) : null);
  /** Medien-Stand fürs Video: mit selbst gefundener Video-ID, damit es synchron mitläuft. */
  const videoMedia = $derived(media && !givenVideo && ownVideo ? { ...media, musicVideoId: ownVideo } : media);
  const videoId = $derived(visible && !gameMode ? (videoMedia?.musicVideoId ?? null) : null);
  const nextVideoId = $derived(videoId ? (media?.nextMusicVideoId ?? null) : null);
  const accent = $derived(accentCss(now.accent));
  // Für Text (Uhr): dunkle Cover-Farben aufhellen, sonst ist die Uhr kaum lesbar.
  const accentText = $derived(accentCss(now.accent && readable(now.accent)));

  // Fenster nur zeigen, solange der Musik-Modus etwas zu zeigen hat
  // (Rust legt es dabei jedes Mal wieder unter die Icons).
  let shown = false;
  $effect(() => {
    const show = active;
    if (show === shown) return;
    shown = show;
    if (show) {
      visible = true;
      api
        .setVideoVisible(true)
        .then(() => shown && playSceneIntro(layers)) // erst animieren, wenn das Fenster wirklich da ist
        .catch((err) => api.reportError("Musik-Modus zeigen", err));
    } else if (untrack(() => gameMode)) {
      hide(); // Spiel startet: sofort weg, keine Animation
    } else {
      playSceneOutro(layers).then(() => !shown && hide()); // inzwischen wieder an? dann bleiben
    }
  });

  function hide() {
    visible = false;
    api.setVideoVisible(false).catch((err) => api.reportError("Musik-Modus verstecken", err));
  }

  // Musik-Pegel → CSS-Variablen --bass/--mid/--high an der Szene (Rand pulsiert, Balken hüpfen).
  // Direkt am Element gesetzt statt über Svelte-Zustand: 30-mal pro Sekunde, ohne Neuzeichnen.
  let sceneElement = $state<HTMLDivElement>();
  let quietTimer: ReturnType<typeof setTimeout> | undefined;
  const shape = shapeLevel;
  function showLevels(levels: api.AudioLevels) {
    const el = sceneElement;
    if (!el) return;
    el.style.setProperty("--bass", shape(levels.bass));
    el.style.setProperty("--mid", shape(levels.mid));
    el.style.setProperty("--high", shape(levels.high));
    el.classList.add("live");
    clearTimeout(quietTimer);
    // Kommt nichts mehr (Pause, Stille): zurück zur ruhigen Ansicht.
    quietTimer = setTimeout(() => {
      el.classList.remove("live");
      for (const name of ["--bass", "--mid", "--high"]) el.style.setProperty(name, "0");
    }, 600);
  }

  onMount(() => {
    const subscriptions = [api.onGameMode((on) => (gameMode = on)), api.onAudioLevels(showLevels)];
    return () => {
      clearTimeout(quietTimer);
      for (const subscription of subscriptions) {
        subscription.then((stop) => stop()).catch((err) => api.reportError("Abmelden", err));
      }
    };
  });
</script>

<!-- Jede Ebene liegt in einem bildschirmgroßen Rahmen, den die Start-Animation bewegt. -->
<div class="scene" style:--accent={accent} style:--accent-text={accentText} bind:this={sceneElement}>
  <div class="layer base" bind:this={layers.backdrop}>
    {#if media?.cover}
      {#key media.cover}
        <img class="cover" src={media.cover} alt="" transition:fade={{ duration: 900 }} />
      {/key}
    {/if}

    <SceneVideos media={videoMedia} {videoId} {nextVideoId} onshowing={(showing) => (videoShowing = showing)} />

    <div class="shade" class:video={videoShowing}></div>
    <div class="top-shade"></div>
  </div>
  <div class="layer" bind:this={layers.glow}>
    <div class="glow"></div>
    <div class="pulse"></div>
  </div>

  <div class="layer" bind:this={layers.clock}><SceneClock /></div>
  <div class="layer" bind:this={layers.queue}><SceneQueue {media} /></div>

  <div class="layer" bind:this={layers.lyrics}>
    {#if lyrics.enabled}
      <div class="layer" transition:fade={{ duration: 400 }}>
        <SceneLyrics lines={now.lines} index={now.lineIndex} {media} />
      </div>
    {/if}
  </div>
</div>

<style>
  .scene {
    position: fixed;
    inset: 0;
    overflow: hidden;
    /* Durchsichtig: beim Ein- und Ausblenden scheint das Desktop-Hintergrundbild durch.
       Die dunkle Grundfarbe trägt die Hintergrund-Ebene (.layer.base). */
    background: transparent;
    user-select: none;
  }

  .layer {
    position: absolute;
    inset: 0;
  }
  .base {
    background: #0a0710;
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

  /* Oben etwas dunkler, damit die Uhr auch auf hellen Videos lesbar bleibt. */
  .top-shade {
    position: absolute;
    inset: 0 0 auto;
    height: 45%;
    background: linear-gradient(to bottom, rgb(0 0 0 / 0.38), transparent);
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

  /* Pulsierender Rand: leuchtet mit dem Bass auf (Musik-Pegel aus Rust, sonst unsichtbar).
     Nur die Durchsichtigkeit ändert sich – das rechnet die Grafikkarte. */
  .pulse {
    position: absolute;
    inset: 0;
    pointer-events: none;
    opacity: calc(var(--bass, 0) * 0.9);
    box-shadow:
      inset 0 0 2.5vmin 1vmin color-mix(in srgb, var(--accent) 75%, white),
      inset 0 0 12vmin 4vmin color-mix(in srgb, var(--accent) 90%, transparent);
    transition: opacity 90ms linear;
    will-change: opacity;
  }
</style>
