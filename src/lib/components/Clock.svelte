<script lang="ts">
  import { onMount } from "svelte";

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

<div class="clock" title={now.toLocaleDateString("de-DE", { dateStyle: "full" })}>
  <span class="time">{time}</span>
  <span class="date">{date}</span>
</div>

<style>
  .clock {
    display: flex;
    flex-direction: column;
    align-items: center;
    justify-content: center;
    height: 100%;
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
</style>
