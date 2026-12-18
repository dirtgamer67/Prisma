<script lang="ts">
  // Start-Knopf: öffnet/schließt das Glas-Startmenü über dem Dock (die Windows-Taste
  // öffnet weiter das Windows-Startmenü).
  import { reportError, toggleStartMenu } from "../api";

  let button: HTMLButtonElement;

  function open() {
    // Linke obere Ecke des Balkens, an der das Menü ausgerichtet wird.
    const bar = button.closest(".bar") ?? button;
    const rect = bar.getBoundingClientRect();
    toggleStartMenu({ x: rect.left, y: rect.top }).catch((err) => reportError("Startmenü öffnen", err));
  }
</script>

<!-- Eigenes Symbol: ein Prisma, das einen Lichtstrahl in Farben zerlegt. -->
<button class="start" bind:this={button} aria-label="Start" title="Start" onclick={open}>
  <svg viewBox="0 0 32 32" aria-hidden="true">
    <defs>
      <linearGradient id="prism-face" x1="0" y1="0" x2="1" y2="1">
        <stop offset="0" stop-color="#ffffff" stop-opacity="0.95" />
        <stop offset="1" stop-color="#ffffff" stop-opacity="0.45" />
      </linearGradient>
    </defs>
    <path d="M2 16 H11" stroke="#fff" stroke-width="1.6" stroke-linecap="round" opacity="0.8" />
    <path d="M16 5 L25 25 H7 Z" fill="url(#prism-face)" stroke="#fff" stroke-width="1.2" stroke-linejoin="round" />
    <path d="M21 15 L30 11" stroke="#ff6b6b" stroke-width="1.6" stroke-linecap="round" />
    <path d="M21.5 16 L30 15.5" stroke="#ffd93d" stroke-width="1.6" stroke-linecap="round" />
    <path d="M22 17 L30 20" stroke="#4dabf7" stroke-width="1.6" stroke-linecap="round" />
  </svg>
</button>

<style>
  .start {
    display: grid;
    place-items: center;
    align-self: center;
    width: 44px;
    height: 44px;
    padding: 0;
    border: none;
    border-radius: 10px;
    background: transparent;
    cursor: default;
    outline: none;
    transition: background 120ms ease;
  }
  .start:hover {
    background: rgba(255, 255, 255, 0.14);
  }
  .start:active {
    background: rgba(255, 255, 255, 0.08);
  }
  svg {
    width: 30px;
    height: 30px;
    filter: drop-shadow(0 1px 2px rgba(0, 0, 0, 0.4));
  }
</style>
