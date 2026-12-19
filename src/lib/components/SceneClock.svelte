<script lang="ts">
  // Große Uhr im Musik-Modus (MusicScene) – als Liquid Glass: Die Ziffern sind Glas, durch das
  // der Hintergrund (Cover/Video) weichgezeichnet und aufgehellt scheint, mit hellem Lichtrand,
  // Glanz oben und einem Hauch Cover-Farbe. Der Rand atmet mit dem Bass (--bass von audio_meter).
  // Theme „Musik-Modus“ aus oder „Transparenz reduzieren“ → klassische Ziffern (--scene-glass: 0).
  // Kein Sekundentakt: wacht genau zur nächsten vollen Minute auf.
  import { onMount } from "svelte";
  import { maskUrl, textElement, viewBox } from "../glassDigits";

  let now = $state(new Date());

  onMount(() => {
    let timer: ReturnType<typeof setTimeout>;
    const tick = () => {
      now = new Date();
      const msToNextMinute = 60_000 - (now.getSeconds() * 1000 + now.getMilliseconds());
      timer = setTimeout(tick, msToNextMinute + 50);
    };
    tick();
    return () => clearTimeout(timer);
  });

  const time = $derived(now.toLocaleTimeString("de-DE", { hour: "2-digit", minute: "2-digit" }));
  const date = $derived(now.toLocaleDateString("de-DE", { weekday: "short", day: "numeric", month: "short" }));
  const box = $derived(viewBox(time));
  const vb = $derived(`0 0 ${box.width} ${box.height}`);
</script>

<div class="clock">
  <span class="date">{date}</span>
  <div class="digits" style:aspect-ratio="{box.width} / {box.height}" role="timer" aria-label={time}>
    <span class="plain" aria-hidden="true">{time}</span>
    <div class="glass" aria-hidden="true">
      <!-- Schatten unter dem Glas (wird vom Glas-Körper mit weichgezeichnet) -->
      <svg class="shadow" viewBox={vb}>
        {@html textElement(time, 'fill="rgb(0 0 0 / 0.32)" transform="translate(1.4 2.2)"')}
      </svg>
      <!-- Glas-Körper: Hintergrund durch die Ziffern hindurch weichgezeichnet -->
      <div class="body" style:mask-image={maskUrl(time)} style:-webkit-mask-image={maskUrl(time)}></div>
      <!-- Lichtrand und Glanz -->
      <svg class="rim" viewBox={vb}>
        <defs>
          <linearGradient id="clock-shine" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0.1" stop-color="#fff" stop-opacity="0.5" />
            <stop offset="0.45" stop-color="#fff" stop-opacity="0" />
            <stop offset="1" style="stop-color: var(--accent, #fff)" stop-opacity="0.18" />
          </linearGradient>
          <linearGradient id="clock-rim" x1="0" y1="0" x2="0" y2="1">
            <stop offset="0.15" stop-color="#fff" stop-opacity="0.95" />
            <stop offset="0.55" stop-color="#fff" stop-opacity="0.2" />
            <stop offset="0.9" style="stop-color: var(--accent, #fff)" stop-opacity="0.85" />
          </linearGradient>
          <!-- Rand = Fläche minus geschrumpfte Fläche: nur die Außenkante, keine inneren
               Linien bei überlappenden Konturen der Schrift (z. B. die 4) -->
          <filter id="clock-edge" x="-5%" y="-5%" width="110%" height="110%">
            <feMorphology in="SourceAlpha" operator="erode" radius="0.9" result="inner" />
            <feComposite in="SourceGraphic" in2="inner" operator="out" />
          </filter>
        </defs>
        {@html textElement(time, 'fill="url(#clock-shine)"')}
        {@html textElement(time, 'fill="url(#clock-rim)" filter="url(#clock-edge)"')}
      </svg>
    </div>
  </div>
</div>

<style>
  .clock {
    position: absolute;
    top: 4vh;
    left: 50%;
    transform: translateX(-50%);
    display: flex;
    flex-direction: column;
    align-items: center;
    pointer-events: none;
  }

  .date {
    font: 600 2.3vh "Segoe UI Variable Display", "Segoe UI", sans-serif;
    color: rgb(255 255 255 / 0.92);
    text-shadow: 0 0.2vh 0.8vh rgb(0 0 0 / 0.5);
  }

  .digits {
    position: relative;
    height: 30vh;
    margin-top: -0.5vh;
  }

  /* Klassisch: schmale, hohe Ziffern in der Cover-Farbe (wie bei Glass Dock). */
  .plain {
    position: absolute;
    inset: 0;
    display: flex;
    justify-content: center;
    font-family: Bahnschrift, "Segoe UI", sans-serif;
    font-weight: 300;
    font-size: 30vh;
    line-height: 1;
    transform: scaleX(0.62);
    font-variant-numeric: tabular-nums;
    color: var(--accent-text, var(--accent));
    text-shadow:
      0.5vh 0.6vh 0 rgb(0 0 0 / 0.35),
      0 0 2.5vh rgb(0 0 0 / 0.3),
      0 0 5vh color-mix(in srgb, var(--accent) 45%, transparent);
    transition: color 1.2s ease, opacity 0.4s ease;
    opacity: calc(1 - var(--scene-glass, 1));
  }

  .glass {
    position: absolute;
    inset: 0;
    opacity: var(--scene-glass, 1);
    transition: opacity 0.4s ease;
  }
  .glass > * {
    position: absolute;
    inset: 0;
    width: 100%;
    height: 100%;
    overflow: visible;
  }

  .shadow {
    filter: blur(0.5vh);
  }

  .body {
    background: linear-gradient(
      180deg,
      rgb(255 255 255 / 0.3),
      color-mix(in srgb, var(--accent, #fff) 34%, transparent) 58%,
      rgb(255 255 255 / 0.12)
    );
    backdrop-filter: blur(1.4vh) saturate(1.8) brightness(1.2);
    mask-size: 100% 100%;
    mask-repeat: no-repeat;
    transition: background 1.2s ease;
  }

  .rim {
    /* atmet mit dem Bass, solange Musik-Pegel kommen (.live an .scene) */
    opacity: 0.85;
    transition: opacity 0.12s linear;
  }
  :global(.scene.live) .rim {
    opacity: calc(0.7 + var(--bass, 0) * 0.3);
  }

  @media (prefers-reduced-transparency: reduce) {
    .plain {
      opacity: 1;
    }
    .glass {
      display: none;
    }
  }
</style>
