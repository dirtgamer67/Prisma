<script lang="ts">
  // Reiter „Darstellung“: Vorlagen, Glas-Tönung, Deckkraft, Glanz, Ecken. Wirkt sofort im Dock.
  import * as api from "../api";
  import { DEFAULT_THEME, presetName, PRESETS, type Corners, type Theme } from "../theme";
  import { throttle } from "../throttle";
  import SettingToggle from "./SettingToggle.svelte";

  let theme = $state<Theme>({ ...DEFAULT_THEME });
  const active = $derived(presetName(theme));

  $effect(() => {
    api.getTheme().then((t) => (theme = t)).catch((err) => api.reportError("Theme laden", err));
  });

  const send = throttle((next: Theme) => {
    api.setTheme(next).catch((err) => api.reportError("Theme speichern", err));
  }, 80);

  function change(patch: Partial<Theme>) {
    theme = { ...theme, ...patch };
    send($state.snapshot(theme));
  }

  const CORNERS: { value: Corners; label: string }[] = [
    { value: "round", label: "Rund" },
    { value: "small", label: "Klein" },
    { value: "square", label: "Eckig" },
  ];
</script>

<section>
  <h2>Vorlagen</h2>
  <div class="presets">
    {#each PRESETS as preset (preset.name)}
      <button type="button" class="preset" class:active={active === preset.name} onclick={() => change({ ...preset.theme, light: theme.light })}>
        <span
          class="swatch"
          style:background="color-mix(in srgb, {preset.theme.tint} {Math.round(20 + preset.theme.strength * 80)}%, #9aa4b8)"
          style:border-radius="{preset.theme.corners === 'round' ? 8 : preset.theme.corners === 'small' ? 4 : 0}px"
        ></span>
        {preset.name}
      </button>
    {/each}
  </div>

  <h2>Glas</h2>
  <div class="field">
    <span>Tönung</span>
    <input type="color" value={theme.tint} oninput={(event) => change({ tint: event.currentTarget.value })} />
  </div>
  <div class="field">
    <span>Unschärfe</span>
    <input type="range" min="0" max="1" step="0.01" value={theme.blur} oninput={(event) => change({ blur: Number(event.currentTarget.value) })} onchange={() => send.flush()} />
    <span class="value">{theme.blur < 0.005 ? "aus" : `${Math.round(theme.blur * 100)} %`}</span>
  </div>
  <div class="field">
    <span>Farbe deckt</span>
    <input type="range" min="0" max="1" step="0.01" value={theme.strength} oninput={(event) => change({ strength: Number(event.currentTarget.value) })} onchange={() => send.flush()} />
    <span class="value">{Math.round(theme.strength * 100)} %</span>
  </div>
  <div class="field">
    <span>Glanz</span>
    <input type="range" min="0" max="1" step="0.01" value={theme.sheen} oninput={(event) => change({ sheen: Number(event.currentTarget.value) })} onchange={() => send.flush()} />
    <span class="value">{Math.round(theme.sheen * 100)} %</span>
  </div>
  <div class="field">
    <span>Ecken</span>
    <div class="segments">
      {#each CORNERS as corner (corner.value)}
        <button type="button" class:active={theme.corners === corner.value} onclick={() => change({ corners: corner.value })}>{corner.label}</button>
      {/each}
    </div>
  </div>

  <h2>Effekte</h2>
  <SettingToggle label="Lichteffekte" hint="Licht folgt der Maus, Glas wirkt dick, Icons federn beim Klick" checked={theme.light} onchange={(light) => change({ light })} />
</section>

<style>
  h2 {
    margin: 0 0 10px;
    font-size: 13px;
    font-weight: 600;
    color: rgba(255, 255, 255, 0.6);
  }
  h2:not(:first-child) {
    margin-top: 22px;
  }
  .presets {
    display: grid;
    grid-template-columns: repeat(4, 1fr);
    gap: 10px;
  }
  button {
    border: 0;
    color: inherit;
    font: inherit;
    cursor: default;
  }
  .preset {
    display: flex;
    flex-direction: column;
    align-items: center;
    gap: 6px;
    padding: 10px 6px 8px;
    border-radius: 10px;
    background: rgba(255, 255, 255, 0.05);
    font-size: 12px;
  }
  .preset:hover {
    background: rgba(255, 255, 255, 0.1);
  }
  .preset.active {
    box-shadow: inset 0 0 0 2px #5b8cff;
  }
  .swatch {
    width: 100%;
    height: 26px;
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.35), inset 0 0 0 1px rgba(255, 255, 255, 0.2);
  }
  .field {
    display: grid;
    grid-template-columns: 110px 1fr 48px;
    align-items: center;
    gap: 12px;
    padding: 8px 0;
  }
  .value {
    text-align: right;
    font-variant-numeric: tabular-nums;
    color: rgba(255, 255, 255, 0.7);
  }
  input[type="range"] {
    accent-color: #5b8cff;
  }
  input[type="color"] {
    width: 48px;
    height: 28px;
    padding: 0;
    border: 1px solid rgba(255, 255, 255, 0.2);
    border-radius: 6px;
    background: transparent;
  }
  .segments {
    display: flex;
    gap: 4px;
    padding: 3px;
    border-radius: 8px;
    background: rgba(255, 255, 255, 0.06);
    justify-self: start;
  }
  .segments button {
    padding: 5px 14px;
    border-radius: 6px;
    background: transparent;
  }
  .segments button.active {
    background: rgba(255, 255, 255, 0.16);
  }
</style>
