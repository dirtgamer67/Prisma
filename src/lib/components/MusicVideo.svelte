<script lang="ts">
  // Musikvideo im Musik-Modus (MusicScene): spielt stumm das Video zum laufenden Lied
  // und hält es im Gleichschritt mit der Musik (Regeln in videoSync.ts).
  // Meldet über `onshowing`, ob es gerade sichtbar läuft – sonst zeigt die Szene das Cover.
  // `standby`: lädt vor (SceneVideos) – spielt unsichtbar ab 0 s, ohne Nachregeln.
  import { onMount, untrack } from "svelte";
  import * as api from "$lib/api";
  import { positionAt } from "$lib/mediaClock";
  import type { MediaInfo } from "$lib/types";
  import { createDriftStats, nextSeekLead, syncStep } from "$lib/videoSync";
  import { markVideoFailed, videoFailed } from "$lib/videoFailures.svelte";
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

  interface Props {
    media: MediaInfo | null;
    /** Video, das laufen soll (null = keins). */
    videoId: string | null;
    /** Nur vorladen: unsichtbar, ab 0 s, nicht im Takt der Musik. */
    standby?: boolean;
    onshowing: (showing: boolean) => void;
  }
  let { media, videoId, standby = false, onshowing }: Props = $props();

  let src = $state<string | null>(null);
  let frame = $state<HTMLIFrameElement>();

  // Stand des Players – ändert sich viermal pro Sekunde, braucht kein Neuzeichnen.
  let report: PlayerReport = { ...EMPTY_REPORT };
  let ready = false;
  let heard = false;
  let loadedId: string | null = null;
  let visible = $state(false); // läuft sichtbar (steuert das Einblenden)
  let requestedAt = 0;
  let started = false;
  let playingSince = 0; // seit wann der Player ununterbrochen spielt (0 = gerade nicht)
  let aligned = false;
  let lastSeekAt = 0;
  let checkSeek = false;
  let seekLead = 0.3;
  // Alle ~30 s eine Zeile mit der mittleren Abweichung ins Log.
  const driftStats = createDriftStats(60, (average, max) =>
    api.logInfo(`Musikvideo-Sync: Abweichung Ø ${average.toFixed(0)} ms, max ${max.toFixed(0)} ms, Vorhalt ${seekLead} s`),
  );

  const wanted = $derived(videoId && !videoFailed(videoId) ? videoId : null);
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
    if (!playing || !src || standby) return;
    const timer = setInterval(syncTick, SYNC_INTERVAL_MS);
    return () => clearInterval(timer);
  });

  // Vom Vorladen zum sichtbaren Player: sofort an die Stelle der Musik springen.
  // YouTubes Einblendung ist dann meist schon vorbei → gleich zeigen.
  let wasStandby = untrack(() => standby);
  $effect(() => {
    const now = standby;
    untrack(() => {
      if (now === wasStandby) return;
      wasStandby = now;
      if (now) return hideNow();
      const target = targetSeconds(Date.now());
      if (target !== null && ready && report.state === PLAYING) {
        aligned = true;
        seek(target + seekLead);
      }
      hideCaptions();
      revealSoon();
    });
  });

  function loadVideo(id: string) {
    loadedId = id;
    report = { ...EMPTY_REPORT };
    requestedAt = Date.now();
    started = false;
    aligned = false;
    playingSince = 0;
    hideNow(); // neues Video: erst zeigen, wenn YouTubes Einblendung vorbei ist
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
    hideNow();
  }

  function setVisible(show: boolean) {
    if (visible === show) return;
    visible = show;
    onshowing(show);
  }

  // Nach jedem (Wieder-)Start blendet YouTube ~3 s Titel und Knöpfe ein (lässt sich nicht
  // abschalten). So lange bleibt das Cover stehen; erst danach wird das Video eingeblendet.
  const REVEAL_AFTER_MS = 3200;
  let revealTimer: ReturnType<typeof setTimeout> | undefined;

  /** Kurz warten nach einem Sprung, damit kein falsches Bild aufblitzt. */
  const AFTER_PROMOTE_MS = 400;

  function revealSoon() {
    if (standby || visible || revealTimer) return;
    const waited = playingSince ? Date.now() - playingSince : 0;
    revealTimer = setTimeout(() => {
      revealTimer = undefined;
      if (report.state === PLAYING && isCurrent() && playing && !standby) setVisible(true);
    }, Math.max(AFTER_PROMOTE_MS, REVEAL_AFTER_MS - waited));
  }

  function hideNow() {
    clearTimeout(revealTimer);
    revealTimer = undefined;
    setVisible(false);
  }

  /** Untertitel aus – manche Videos schalten sie von sich aus ein. YouTube lädt sie bei
   *  jedem neuen Video erst kurz NACH dem Start; darum mehrmals (sofort, 1,5 s, 4 s). */
  let captionTimers: ReturnType<typeof setTimeout>[] = [];
  function hideCaptions() {
    captionTimers.forEach(clearTimeout);
    const off = () => {
      if (!frame) return;
      sendCommand(frame, "setOption", ["captions", "track", {}]);
      sendCommand(frame, "unloadModule", ["captions"]);
      sendCommand(frame, "unloadModule", ["cc"]);
    };
    off();
    captionTimers = [1500, 4000].map((ms) => setTimeout(off, ms));
  }

  function applyPlayState() {
    // Pausiert zeigt YouTube Titel und Play-Knopf (lässt sich nicht abschalten) –
    // dann lieber das Cover. Wieder sichtbar, wenn das Video eine Weile läuft.
    if (!playing) hideNow();
    if (ready && frame) sendCommand(frame, playing ? "playVideo" : "pauseVideo");
  }

  /** Wo die Musik gerade steht (s) – nur, wenn sie zum geladenen Video gehört. */
  function targetSeconds(nowMs: number): number | null {
    if (standby) return null; // vorladen: ab Anfang, nicht im Takt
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
    if (report.state !== PLAYING) playingSince = 0;
    else if (!playingSince) {
      playingSince = Date.now();
      hideCaptions(); // bei jedem (Wieder-)Start
    }
    if (report.state === PLAYING) {
      if (!started) {
        started = true;
        api.logInfo(`Musikvideo ${loadedId} läuft nach ${Date.now() - requestedAt} ms`);
      }
      revealSoon();
    } else if (report.state === ENDED || report.state === PAUSED) {
      hideNow(); // sonst zeigt YouTube Titel, Play-Knopf oder Vorschläge
    }
  }

  function onPlayerError(code: number) {
    // 101/150: Einbetten verboten, 100: Video gelöscht/privat, 2/5: ungültig.
    api.logInfo(`Musikvideo ${loadedId} übersprungen (YouTube-Fehler ${code})`);
    if (loadedId) markVideoFailed(loadedId); // MusicScene nimmt dann das nächste passende Video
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
    driftStats.add(Math.abs(drift) * 1000);
  }

  function seek(toS: number) {
    sendCommand(frame, "seekTo", [toS, true]);
    lastSeekAt = Date.now();
    checkSeek = true;
  }

  onMount(() => {
    window.addEventListener("message", onMessage);
    return () => {
      window.removeEventListener("message", onMessage);
      clearTimeout(revealTimer);
      captionTimers.forEach(clearTimeout);
    };
  });
</script>

<div class="stage" class:showing={visible}>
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
  /* Video füllt den Bildschirm wie ein Hintergrundbild (Ränder werden abgeschnitten).
     Unsichtbar, bis es wirklich läuft – darunter liegt das Cover der Szene. */
  .stage {
    position: fixed;
    inset: 0;
    overflow: hidden;
    background: #000;
    opacity: 0;
    transition: opacity 0.6s ease;
  }

  .stage.showing {
    opacity: 1;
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
