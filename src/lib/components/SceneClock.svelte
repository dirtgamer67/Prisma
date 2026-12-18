<script lang="ts">
  // Große Uhr im Musik-Modus (MusicScene) in der Akzentfarbe.
  // Kein Sekundentakt: wacht genau zur nächsten vollen Minute auf.
  import { onMount } from "svelte";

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
</script>

<div class="clock">
  <span class="date">{date}</span>
  <span class="time">{time}</span>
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

  /* Schmale, hohe Ziffern wie bei Glass Dock – Bahnschrift ist bei Windows dabei. */
  .time {
    font-family: Bahnschrift, "Segoe UI", sans-serif;
    font-weight: 300;
    font-size: 30vh;
    line-height: 1;
    /* Seitlich stauchen: hohe, schmale Ziffern (die Breiten-Achse von Bahnschrift
       greift bei Systemschriften in WebView2 nicht). */
    display: inline-block;
    transform: scaleX(0.62);
    margin-top: -0.5vh;
    font-variant-numeric: tabular-nums;
    color: var(--accent-text, var(--accent));
    text-shadow:
      0.5vh 0.6vh 0 rgb(0 0 0 / 0.35),
      0 0 2.5vh rgb(0 0 0 / 0.3),
      0 0 5vh color-mix(in srgb, var(--accent) 45%, transparent);
    transition: color 1.2s ease;
  }
</style>
