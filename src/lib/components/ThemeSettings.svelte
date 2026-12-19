<script lang="ts">
  // Reiter „Darstellung“: Vorlagen, Glas-Tönung, Deckkraft, Glanz, Ecken, Liquid Glass. Wirkt sofort.
  import * as api from "../api";
  import { DEFAULT_THEME, presetName, PRESETS, type Corners, type GlassVariant, type Theme } from "../theme";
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

  const VARIANTS: { value: GlassVariant; label: string }[] = [
    { value: "regular", label: "Normal" },
    { value: "clear", label: "Klar" },
  ];
</script>

<section>
  <h2>Vorlagen</h2>
  <div class="presets">
    {#each PRESETS as preset (preset.name)}
      <button type="button" class="preset lg-chip" class:active={active === preset.name} onclick={() => change({ ...preset.theme })}>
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
  <SettingToggle label="Tönung" hint="Aus: Dock und Panels ohne Farbe, nur das Glas" checked={theme.tinted} onchange={(tinted) => change({ tinted })} />
  <div class="field">
    <span>Farbe</span>
    <input type="color" value={theme.tint} disabled={!theme.tinted} oninput={(event) => change({ tint: event.currentTarget.value })} />
  </div>
  <div class="field">
    <span>Unschärfe</span>
    <input class="lg-range" type="range" min="0" max="1" step="0.01" value={theme.blur} oninput={(event) => change({ blur: Number(event.currentTarget.value) })} onchange={() => send.flush()} />
    <span class="value">{theme.blur < 0.005 ? "aus" : `${Math.round(theme.blur * 100)} %`}</span>
  </div>
  <div class="field">
    <span>Farbe deckt</span>
    <input class="lg-range" type="range" min="0" max="1" step="0.01" value={theme.strength} disabled={!theme.tinted} oninput={(event) => change({ strength: Number(event.currentTarget.value) })} onchange={() => send.flush()} />
    <span class="value">{Math.round(theme.strength * 100)} %</span>
  </div>
  <div class="field">
    <span>Glanz</span>
    <input class="lg-range" type="range" min="0" max="1" step="0.01" value={theme.sheen} oninput={(event) => change({ sheen: Number(event.currentTarget.value) })} onchange={() => send.flush()} />
    <span class="value">{Math.round(theme.sheen * 100)} %</span>
  </div>
  <div class="field">
    <span>Ecken</span>
    <div class="segments">
      {#each CORNERS as corner (corner.value)}
        <button type="button" class:lg-chip={theme.corners === corner.value} class:active={theme.corners === corner.value} onclick={() => change({ corners: corner.value })}>{corner.label}</button>
      {/each}
    </div>
  </div>

  <h2>Liquid Glass</h2>
  <div class="field">
    <span>Variante</span>
    <div class="segments">
      {#each VARIANTS as variant (variant.value)}
        <button type="button" class:lg-chip={theme.variant === variant.value} class:active={theme.variant === variant.value} onclick={() => change({ variant: variant.value })}>{variant.label}</button>
      {/each}
    </div>
    <span></span>
  </div>
  <p class="note">„Normal“ deckt mehr und ist gut lesbar, „Klar“ lässt mehr vom Hintergrund durch.</p>
  <SettingToggle label="Panels über dem Dock" hint="Kontrollzentrum, Mini-Player, Menüs, Fenster-Vorschau, Tray" checked={theme.panels} onchange={(panels) => change({ panels })} />
  <SettingToggle label="Fenster" hint="Suche, Startmenü und dieses Einstellungsfenster" checked={theme.windows} onchange={(windows) => change({ windows })} />
  <SettingToggle label="Musik-Modus" hint="Glas-Uhr und klare Glas-Karten über dem Video" checked={theme.scene} onchange={(scene) => change({ scene })} />
  <SettingToggle label="Transparenz reduzieren" hint="Alle Flächen fast deckend – am besten lesbar" checked={theme.reduceTransparency} onchange={(reduceTransparency) => change({ reduceTransparency })} />

  <h2>Effekte</h2>
  <SettingToggle label="Lichteffekte" hint="Licht folgt der Maus, Glas wirkt dick, Icons federn beim Klick" checked={theme.light} onchange={(light) => change({ light })} />
  <SettingToggle label="Blasen-Animation" hint="Panels, Startmenü und Suche lösen sich wie eine Glas-Blase vom Dock" checked={theme.bubbles} onchange={(bubbles) => change({ bubbles })} />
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
    font-size: 12px;
  }
  .preset.active {
    box-shadow:
      inset 0 0 0 2px rgba(91, 140, 255, 0.9),
      inset 0 1px 0 rgba(255, 255, 255, 0.4),
      0 0 14px -2px rgba(91, 140, 255, 0.5);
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
  .note {
    margin: -2px 0 6px;
    font-size: 12px;
    color: rgba(255, 255, 255, 0.6);
  }
  .value {
    text-align: right;
    font-variant-numeric: tabular-nums;
    color: rgba(255, 255, 255, 0.7);
  }
  .lg-range:disabled {
    opacity: 0.4;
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
    background: rgba(0, 0, 0, 0.14);
    box-shadow: inset 0 1px 2px rgba(0, 0, 0, 0.3), inset 0 0 0 1px rgba(255, 255, 255, 0.06);
    justify-self: start;
  }
  .segments button {
    padding: 5px 14px;
    border-radius: 6px;
    background: transparent;
  }
</style>
