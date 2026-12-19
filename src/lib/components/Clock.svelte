<script lang="ts">
  import { onMount } from "svelte";
  // Klick auf die Uhr öffnet den Kalender im Kontrollzentrum (wie bei Windows).
  let { onclick }: { onclick?: () => void } = $props();

  let now = $state(new Date());

  // Kein Sekundentakt: Wir wachen genau zur nächsten vollen Minute auf.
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
  const date = $derived(
    now.toLocaleDateString("de-DE", { weekday: "short", day: "2-digit", month: "2-digit" }),
  );
</script>

<button class="clock" title={now.toLocaleDateString("de-DE", { dateStyle: "full" })} aria-label="Kalender" {onclick}>
  <span class="time">{time}</span>
  <span class="date">{date}</span>
</button>

<style>
  .clock {
    border: 0;
    border-radius: 10px;
    margin: auto 0;
    height: 40px;
    background: transparent;
    font: inherit;
    cursor: default;
    transition: background 0.15s ease;
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    padding: 0 10px;
    color: var(--text);
    text-shadow: var(--text-shadow);
    line-height: 1.15;
    font-variant-numeric: tabular-nums;
  }
  .time {
    font-size: 17px;
    font-weight: 600;
  }
  .date {
    font-size: 11px;
    opacity: 0.8;
  }
  .clock:hover {
    background: rgba(255, 255, 255, 0.12);
  }
</style>
