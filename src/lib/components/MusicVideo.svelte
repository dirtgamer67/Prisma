<script lang="ts">
  // Musikvideo hinter den Desktop-Icons: spielt stumm das Video zum laufenden Lied
  // und hält es im Gleichschritt mit der Musik (Regeln in videoSync.ts).
  import { onMount, untrack } from "svelte";
  import * as api from "$lib/api";
  import { positionAt } from "$lib/mediaClock";
  import type { MediaInfo } from "$lib/types";
  import { nextSeekLead, syncStep } from "$lib/videoSync";
  import { createVideoSwitch } from "$lib/videoSwitch.svelte";
  import {
    EMBED_ORIGIN,
    EMPTY_REPORT,
    ENDED,
    PAUSED,
    PLAYING,
    embedUrl,
    readMessage,
    sendCommand,
    startListening,
    videoTimeAt,
    type PlayerReport,
  } from "$lib/youtubeEmbed";

  /** Nachregeln nur, solange Musik läuft – dann zweimal pro Sekunde. */
  const SYNC_INTERVAL_MS = 500;
  /** Nach einem Sprung warten, bis der Player wieder sauber meldet. */
  const AFTER_SEEK_MS = 1500;
  /** Beim Start genauer ausrichten (der Player startet nur auf ganze Sekunden). */
  const FIRST_ALIGN_S = 0.25;
  /** Alle so viele Messungen (~30 s) eine Zeile mit der Abweichung ins Log. */
  const STATS_EVERY = 60;

  let media = $state<MediaInfo | null>(null);
  let gameMode = $state(false);
  let failed = $state<string[]>([]); // Videos, die nicht eingebettet werden dürfen
  let src = $state<string | null>(null);
  let frame = $state<HTMLIFrameElement>();

  // Stand des Players – ändert sich viermal pro Sekunde, braucht kein Neuzeichnen.
  let report: PlayerReport = { ...EMPTY_REPORT };
  let ready = false;
  let heard = false;
  let loadedId: string | null = null;
  let visible = false;
  let requestedAt = 0;
  let started = false;
  let aligned = false;
  let lastSeekAt = 0;
  let checkSeek = false;
  let seekLead = 0.3;
  let drifts: number[] = [];

  const videoSwitch = createVideoSwitch(); // Video-Knopf im Musik-Widget
  const wanted = $derived(
    videoSwitch.enabled && !gameMode && media?.musicVideoId && !failed.includes(media.musicVideoId) ? media.musicVideoId : null,
  );
  const playing = $derived(media?.playing ?? false);

  // Anderes Lied → anderes Video (oder keins).
  $effect(() => {
    const id = wanted;
    untrack(() => {
      if (id === loadedId) return;
      if (id) loadVideo(id);
      else stopVideo();
    });
  });

  // Musik pausiert → Video pausiert.
  $effect(() => {
    void playing;
    untrack(applyPlayState);
  });

  // Nachregeln nur, solange Musik spielt und ein Player da ist.
  $effect(() => {
    if (!playing || !src) return;
    const timer = setInterval(syncTick, SYNC_INTERVAL_MS);
    return () => clearInterval(timer);
  });

  function loadVideo(id: string) {
    loadedId = id;
    report = { ...EMPTY_REPORT };
    requestedAt = Date.now();
    started = false;
    aligned = false;
    const startS = (targetSeconds(requestedAt) ?? 0) + seekLead;
    if (ready && frame) {
      // Player ist schon geladen: nur das Video tauschen (schneller als neu laden).
      sendCommand(frame, "loadVideoById", [{ videoId: id, startSeconds: startS }]);
    } else {
      src = embedUrl(id, startS, location.origin);
    }
  }

  function stopVideo() {
    loadedId = null;
    ready = false;
    heard = false;
    src = null; // iframe weg = kein Speicher, keine Rechenzeit
    report = { ...EMPTY_REPORT };
    setVisible(false);
  }

  function setVisible(show: boolean) {
    if (visible === show) return;
    visible = show;
    api.setVideoVisible(show).catch((err) => api.reportError("Musikvideo zeigen/verstecken", err));
  }

  function applyPlayState() {
    // Pausiert zeigt YouTube Titel und Play-Knopf (lässt sich nicht abschalten) –
    // dann lieber den normalen Hintergrund. Wieder sichtbar, sobald das Video läuft.
    if (!playing) setVisible(false);
    if (ready && frame) sendCommand(frame, playing ? "playVideo" : "pauseVideo");
  }

  /** Wo die Musik gerade steht (s) – nur, wenn sie zum geladenen Video gehört. */
  function targetSeconds(nowMs: number): number | null {
    if (!media || media.musicVideoId !== loadedId) return null;
    const position = positionAt(media, nowMs);
    return position === null ? null : position / 1000;
  }

  function onFrameLoad() {
    heard = false;
    let tries = 0;
    const hello = () => {
      if (heard || !frame || tries++ > 20) return;
      startListening(frame);
      setTimeout(hello, 250);
    };
    hello();
  }

  function onMessage(event: MessageEvent) {
    if (event.origin !== EMBED_ORIGIN || !frame || event.source !== frame.contentWindow) return;
    heard = true;
    const message = readMessage(report, event.data, Date.now());
    if (message.kind === "ready") {
      ready = true;
      applyPlayState();
    } else if (message.kind === "error") {
      onPlayerError(message.code);
    } else if (message.kind === "report") {
      report = message.report;
      onReport();
    }
  }

  function isCurrent(): boolean {
    return report.videoId === null || report.videoId === loadedId;
  }

  function onReport() {
    if (!isCurrent()) return;
    if (report.state === PLAYING) {
      if (!started) {
        started = true;
        api.logInfo(`Musikvideo ${loadedId} läuft nach ${Date.now() - requestedAt} ms`);
      }
      setVisible(true);
    } else if (report.state === ENDED || report.state === PAUSED) {
      setVisible(false); // sonst zeigt YouTube Titel, Play-Knopf oder Vorschläge
    }
  }

  function onPlayerError(code: number) {
    // 101/150: Einbetten verboten, 100: Video gelöscht/privat, 2/5: ungültig.
    api.logInfo(`Musikvideo ${loadedId} übersprungen (YouTube-Fehler ${code})`);
    if (loadedId) failed = [...failed.slice(-50), loadedId];
    stopVideo();
  }

  function syncTick() {
    const now = Date.now();
    const target = targetSeconds(now);
    if (target === null || !ready || !frame || report.state !== PLAYING || !isCurrent()) return;
    if (now - lastSeekAt < AFTER_SEEK_MS) return;

    const video = videoTimeAt(report, now);
    const drift = video - target;
    if (checkSeek) {
      checkSeek = false;
      seekLead = nextSeekLead(seekLead, drift);
    }
    if (!aligned) {
      aligned = true;
      if (Math.abs(drift) > FIRST_ALIGN_S) return seek(target + seekLead);
    }
    const step = syncStep(video, target, report.rate, seekLead);
    if (step.kind === "seek") return seek(step.to);
    if (step.kind === "rate") sendCommand(frame, "setPlaybackRate", [step.rate]);
    collectStats(drift);
  }

  function seek(toS: number) {
    sendCommand(frame, "seekTo", [toS, true]);
    lastSeekAt = Date.now();
    checkSeek = true;
  }

  function collectStats(drift: number) {
    drifts.push(Math.abs(drift) * 1000);
    if (drifts.length < STATS_EVERY) return;
    const average = drifts.reduce((sum, d) => sum + d, 0) / drifts.length;
    api.logInfo(
      `Musikvideo-Sync: Abweichung Ø ${average.toFixed(0)} ms, max ${Math.max(...drifts).toFixed(0)} ms, Vorhalt ${seekLead} s`,
    );
    drifts = [];
  }

  onMount(() => {
    window.addEventListener("message", onMessage);
    const subscriptions = [
      api.onMediaChanged((next) => (media = next)),
      api.onGameMode((active) => (gameMode = active)),
    ];
    api
      .getMedia()
      .then((current) => (media = current))
      .catch((err) => api.reportError("Musik-Stand laden", err));
    return () => {
      window.removeEventListener("message", onMessage);
      for (const subscription of subscriptions) {
        subscription.then((stop) => stop()).catch((err) => api.reportError("Abmelden", err));
      }
    };
  });
</script>

<div class="stage">
  {#if src}
    <iframe
      bind:this={frame}
      {src}
      title="Musikvideo"
      allow="autoplay; encrypted-media"
      referrerpolicy="strict-origin-when-cross-origin"
      tabindex="-1"
      onload={onFrameLoad}
    ></iframe>
  {/if}
</div>

<style>
  /* Video füllt den Bildschirm wie ein Hintergrundbild (Ränder werden abgeschnitten). */
  .stage {
    position: fixed;
    inset: 0;
    overflow: hidden;
    background: #000;
  }

  iframe {
    position: absolute;
    top: 50%;
    left: 50%;
    width: max(100vw, 177.78vh);
    height: max(100vh, 56.25vw);
    transform: translate(-50%, -50%);
    border: 0;
    pointer-events: none;
  }
</style>
