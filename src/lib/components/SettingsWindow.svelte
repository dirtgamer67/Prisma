<script lang="ts">
  // Einstellungsfenster mit Reitern (Vorbild: Einstellungen des alten Glass Dock).
  // Oben die Titelleiste zum Verschieben, × oder Esc schließt.
  import { getVersion } from "@tauri-apps/api/app";
  import * as api from "../api";
  import { liquidLight } from "../liquidLight";
  import { createLyricsSwitch, createVideoSwitch } from "../videoSwitch.svelte";
  import SettingToggle from "./SettingToggle.svelte";
  import JarvisKeySetting from "./JarvisKeySetting.svelte";
  import ThemeSettings from "./ThemeSettings.svelte";

  type Tab = "look" | "music" | "dock" | "info";
  const TABS: { id: Tab; label: string }[] = [
    { id: "look", label: "Darstellung" },
    { id: "music", label: "Musik" },
    { id: "dock", label: "Dock" },
    { id: "info", label: "Info" },
  ];
  let tab = $state<Tab>("look");

  let settings = $state<api.AppSettings | null>(null);
  let version = $state("");
  const musicMode = createVideoSwitch();
  const lyricsShown = createLyricsSwitch();
  /** Schalter, die erst nach einem Neustart wirken – Hinweis zeigen, sobald einer geändert wurde. */
  let needsRestart = $state(false);

  $effect(() => {
    api.getAppSettings().then((s) => (settings = s)).catch((err) => api.reportError("Einstellungen laden", err));
    getVersion().then((v) => (version = v)).catch((err) => api.reportError("Version", err));
    const onKey = (event: KeyboardEvent) => event.key === "Escape" && close();
    window.addEventListener("keydown", onKey);
    return () => window.removeEventListener("keydown", onKey);
  });

  function set(key: keyof api.AppSettings, value: boolean, restart = false) {
    if (!settings) return;
    const before = settings[key];
    settings[key] = value;
    if (restart) needsRestart = true;
    api.setAppSetting(key, value).catch((err) => {
      if (settings) settings[key] = before;
      api.reportError("Einstellung speichern", err);
    });
  }

  function close() {
    api.closeSettingsWindow().catch((err) => api.reportError("Einstellungen schließen", err));
  }
</script>

<div class="window lg lg-window" use:liquidLight>
  <header data-tauri-drag-region>
    <span class="title" data-tauri-drag-region>Prisma · Einstellungen</span>
    <button type="button" class="close" aria-label="Schließen" onclick={close}>✕</button>
  </header>

  <div class="body">
    <nav>
      {#each TABS as t (t.id)}
        <button type="button" class="tab" class:lg-chip={tab === t.id} class:active={tab === t.id} onclick={() => (tab = t.id)}>{t.label}</button>
      {/each}
    </nav>

    <main>
      {#if tab === "look"}
        <ThemeSettings />
      {:else if tab === "music"}
        <div class="list">
          <SettingToggle label="Musik-Modus" hint="Musikvideo bzw. Cover als Desktop-Hintergrund" checked={musicMode.enabled} onchange={() => musicMode.toggle()} />
          <SettingToggle label="Songtext anzeigen" hint="Im Widget und im Musik-Modus" checked={lyricsShown.enabled} onchange={() => lyricsShown.toggle()} />
          {#if settings}
            <SettingToggle label="Songtexte von lrclib.net laden" hint="Schickt Titel und Interpret an lrclib.net" checked={settings.lyrics} onchange={(v) => set("lyrics", v)} />
            <SettingToggle label="Visualizer" hint="Dock-Rand pulsiert zur Musik" checked={settings.visualizer} onchange={(v) => set("visualizer", v)} />
          {/if}
        </div>
      {:else if tab === "dock" && settings}
        <div class="list">
          <SettingToggle label="Windows-Taskleiste ersetzen" hint="Notfall: Strg+Alt+Umschalt+T holt sie zurück" checked={settings.replaceTaskbar} onchange={(v) => set("replaceTaskbar", v, true)} />
          <SettingToggle label="Platz für das Dock freihalten" hint="Maximierte Fenster enden über dem Dock" checked={settings.reserveDockSpace} onchange={(v) => set("reserveDockSpace", v, true)} />
          <SettingToggle label="Tray-Icons im Dock" hint="Symbole der Programme neben der Uhr" checked={settings.trayIcons} onchange={(v) => set("trayIcons", v, true)} />
          <SettingToggle label="Echtes Glas" hint="Glas bricht den Hintergrund am Rand – Prisma fehlt dann auf Screenshots" checked={settings.realGlass} onchange={(v) => set("realGlass", v, true)} />
          <SettingToggle label="Jarvis im Dock" hint="Kugel neben der Lupe für den Sprachassistenten aus Dokumente\Jarvis" checked={settings.jarvis} onchange={(v) => set("jarvis", v, true)} />
        </div>
        {#if settings.jarvis}
          <JarvisKeySetting />
        {/if}
        {#if needsRestart}
          <p class="note">Diese Änderungen gelten nach dem nächsten Start von Prisma.</p>
        {/if}
      {:else if tab === "info"}
        <div class="info">
          <p class="big">Prisma {version}</p>
          <p>Eigenes Glas-Dock für Windows 11.</p>
          <p>Notfall-Taste: <kbd>Strg</kbd> + <kbd>Alt</kbd> + <kbd>Umschalt</kbd> + <kbd>T</kbd> holt die Windows-Taskleiste zurück.</p>
          <p>Einstellungen: <code>%APPDATA%\prisma\settings.json</code><br />Log: <code>%APPDATA%\prisma\logs\prisma.log</code></p>
        </div>
      {/if}
    </main>
  </div>
</div>

<style>
  :global(body) {
    color: #fff;
  }
  /* Glas wie Suche und Startmenü: Klassen „lg lg-window“ (Kante, Lichtfleck, Glanz),
     Acrylic dahinter: window_glass.rs. Ecken wie die Fensterecken von Windows (8 px). */
  .window {
    position: relative;
    display: flex;
    flex-direction: column;
    height: 100vh;
    box-sizing: border-box;
    border-radius: 8px;
    font-family: "Segoe UI Variable Text", "Segoe UI", sans-serif;
    font-size: 13px;
    user-select: none;
  }
  header {
    display: flex;
    align-items: center;
    justify-content: space-between;
    height: 40px;
    padding: 0 6px 0 16px;
  }
  .title {
    font-size: 12px;
    color: rgba(255, 255, 255, 0.7);
  }
  button {
    border: 0;
    color: inherit;
    font: inherit;
    background: transparent;
    cursor: default;
  }
  .close {
    width: 30px;
    height: 30px;
    border-radius: 50%;
    transition: background 0.15s ease, box-shadow 0.15s ease;
  }
  .close:hover {
    background: rgba(196, 43, 28, 0.85);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.35), 0 0 10px rgba(196, 43, 28, 0.5);
  }
  .body {
    display: flex;
    flex: 1;
    min-height: 0;
  }
  nav {
    display: flex;
    flex-direction: column;
    gap: 2px;
    width: 170px;
    padding: 8px 10px;
  }
  nav button {
    padding: 9px 12px;
    border-radius: 8px;
    text-align: left;
    font-size: 14px;
  }
  nav button {
    transition: background 0.15s ease;
  }
  nav button:not(.active):hover {
    background: rgba(255, 255, 255, 0.07);
  }
  main {
    flex: 1;
    overflow-y: auto;
    padding: 12px 22px 22px;
  }
  .list {
    display: flex;
    flex-direction: column;
    gap: 8px;
  }
  .note {
    margin: 14px 0 0;
    color: #ffd27a;
  }
  .info p {
    margin: 0 0 12px;
    line-height: 1.5;
    color: rgba(255, 255, 255, 0.8);
  }
  .info .big {
    font-size: 20px;
    font-weight: 600;
    color: #fff;
  }
  kbd,
  code {
    padding: 1px 5px;
    border-radius: 4px;
    background: rgba(255, 255, 255, 0.1);
    box-shadow: inset 0 1px 0 rgba(255, 255, 255, 0.12);
    font-family: inherit;
    user-select: text;
  }
</style>
