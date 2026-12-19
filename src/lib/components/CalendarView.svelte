<script lang="ts">
  // Monatskalender im Kontrollzentrum: Kalenderwochen, heute hervorgehoben, bundesweite
  // Feiertage markiert (Name beim Darüberfahren), Monate blättern mit ‹ › oder Mausrad.
  import { dayKey, germanHolidays, monthGrid, nextHoliday } from "../calendar";

  const today = new Date();
  const todayKey = dayKey(today);
  let year = $state(today.getFullYear());
  let month = $state(today.getMonth());

  const weeks = $derived(monthGrid(year, month));
  const holidays = $derived(new Map([...germanHolidays(year - 1), ...germanHolidays(year), ...germanHolidays(year + 1)]));
  const title = $derived(new Date(year, month, 1).toLocaleDateString("de-DE", { month: "long", year: "numeric" }));
  const upcoming = nextHoliday(today);
  const isCurrent = $derived(year === today.getFullYear() && month === today.getMonth());

  function shift(by: number) {
    const d = new Date(year, month + by, 1);
    year = d.getFullYear();
    month = d.getMonth();
  }

  function onWheel(event: WheelEvent) {
    shift(event.deltaY > 0 ? 1 : -1);
  }
</script>

<div class="calendar" onwheel={onWheel}>
  <header>
    <button class="nav" aria-label="Vorheriger Monat" onclick={() => shift(-1)}>‹</button>
    <b>{title}</b>
    {#if !isCurrent}
      <button class="today-btn" onclick={() => ((year = today.getFullYear()), (month = today.getMonth()))}>Heute</button>
    {/if}
    <button class="nav" aria-label="Nächster Monat" onclick={() => shift(1)}>›</button>
  </header>

  <div class="grid" role="grid" aria-label={title}>
    <span class="head kw">KW</span>
    {#each ["Mo", "Di", "Mi", "Do", "Fr", "Sa", "So"] as name, i (name)}
      <span class="head" class:weekend={i >= 5}>{name}</span>
    {/each}
    {#each weeks as week (week.days[0].key)}
      <span class="kw">{week.week}</span>
      {#each week.days as day (day.key)}
        {@const holiday = holidays.get(day.key)}
        <span
          class="day"
          class:out={!day.inMonth}
          class:weekend={day.weekend}
          class:holiday={!!holiday}
          class:today={day.key === todayKey}
          title={holiday}
          role="gridcell"
          aria-current={day.key === todayKey ? "date" : undefined}>{day.day}</span
        >
      {/each}
    {/each}
  </div>

  {#if upcoming}
    <p class="next">
      <span class="dot"></span>{upcoming.name}
      {upcoming.inDays === 0 ? "ist heute" : upcoming.inDays === 1 ? "ist morgen" : `in ${upcoming.inDays} Tagen`}
    </p>
  {/if}
</div>

<style>
  .calendar {
    display: flex;
    flex-direction: column;
    gap: 6px;
  }
  header {
    display: flex;
    align-items: center;
    gap: 6px;
  }
  header b {
    flex: 1;
    font-size: 14px;
    text-transform: capitalize;
    padding-left: 4px;
  }
  button {
    border: 0;
    color: inherit;
    font: inherit;
    background: transparent;
    cursor: default;
    border-radius: 8px;
    transition: background 0.15s ease;
  }
  button:hover {
    background: rgba(255, 255, 255, 0.12);
  }
  .nav {
    width: 28px;
    height: 26px;
    font-size: 18px;
  }
  .today-btn {
    padding: 3px 10px;
    font-size: 12px;
    background: rgba(255, 255, 255, 0.1);
  }
  .grid {
    display: grid;
    grid-template-columns: 26px repeat(7, 1fr);
    gap: 2px;
    text-align: center;
    font-variant-numeric: tabular-nums;
  }
  .head {
    font-size: 11px;
    opacity: 0.6;
    padding-bottom: 2px;
  }
  .kw {
    font-size: 10px;
    opacity: 0.4;
    align-self: center;
  }
  .day {
    position: relative;
    height: 26px;
    line-height: 26px;
    border-radius: 13px;
    font-size: 12.5px;
  }
  .weekend {
    color: rgb(255 255 255 / 0.65);
  }
  .out {
    opacity: 0.3;
  }
  .holiday {
    color: #ffb4a8;
  }
  .holiday::after {
    content: "";
    position: absolute;
    left: 50%;
    bottom: 2px;
    width: 4px;
    height: 4px;
    margin-left: -2px;
    border-radius: 50%;
    background: #ff8a78;
  }
  /* Heute: kleine Glas-Perle in Akzentfarbe */
  .today {
    justify-self: center;
    width: 26px;
    color: #fff;
    font-weight: 700;
    background: radial-gradient(circle at 50% 30%, rgb(255 255 255 / 0.45), transparent 60%), color-mix(in srgb, #6cb4ff 75%, transparent);
    box-shadow:
      inset 0 1px 0 rgb(255 255 255 / 0.5),
      inset 0 -1px 2px rgb(0 0 0 / 0.2);
  }
  .next {
    display: flex;
    align-items: center;
    gap: 6px;
    margin: 2px 4px 0;
    font-size: 12px;
    opacity: 0.8;
  }
  .dot {
    width: 6px;
    height: 6px;
    border-radius: 50%;
    background: #ff8a78;
  }
</style>
