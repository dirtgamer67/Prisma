<script lang="ts">
  // Eigener Anthropic-Schlüssel für Jarvis (optional). Ohne denkt Jarvis gratis auf diesem PC (Ollama).
  // Der Schlüssel geht direkt an Jarvis: Er prüft ihn und legt ihn im Windows-Tresor ab.
  // Prisma speichert ihn nirgends und zeigt ihn nie wieder an.
  import { onMount } from "svelte";
  import * as api from "../api";

  let key = $state("");
  let status = $state("");
  let error = $state(false);
  let busy = $state(false);

  onMount(() => {
    // Jarvis meldet das Ergebnis der Prüfung als „meldung“.
    const stop = api.onJarvisEvent((event) => {
      if (!busy || event.name !== "meldung") return;
      status = String(event.args[0] ?? "");
      error = event.args[1] === "fehler";
      busy = false;
    });
    return () => {
      stop.then((unlisten) => unlisten()).catch((err) => api.reportError("Jarvis abmelden", err));
    };
  });

  function send(value: string) {
    busy = true;
    error = false;
    status = value ? "Jarvis prüft den Schlüssel …" : "Wird entfernt …";
    api
      .jarvisAction("schluessel", null, value)
      .then(() => (key = ""))
      .catch((err) => {
        busy = false;
        error = true;
        status = String(err);
      });
  }
</script>

<div class="row lg-chip">
  <div class="text">
    <span class="label">Jarvis: eigener Claude-Schlüssel (optional)</span>
    <span class="hint">Ohne Schlüssel denkt Jarvis gratis auf diesem PC. Mit Schlüssel von platform.claude.com antwortet er klüger und kann im Web suchen (kostet ein paar Cent pro Frage).</span>
    <form
      class="entry"
      onsubmit={(event) => {
        event.preventDefault();
        if (key.trim()) send(key.trim());
      }}
    >
      <input type="password" placeholder="sk-ant-…" autocomplete="off" spellcheck="false" bind:value={key} disabled={busy} aria-label="Anthropic-Schlüssel" />
      <button type="submit" class="lg-chip active" disabled={busy || !key.trim()}>Speichern</button>
      <button type="button" class="lg-chip" disabled={busy} onclick={() => send("")}>Entfernen</button>
    </form>
    {#if status}
      <span class="status" class:error role="status">{status}</span>
    {/if}
  </div>
</div>

<style>
  .row {
    padding: 12px 14px;
    border-radius: 10px;
    margin-top: 8px;
  }
  .text {
    display: flex;
    flex-direction: column;
    gap: 4px;
  }
  .label {
    font-size: 14px;
  }
  .hint {
    font-size: 12px;
    color: rgba(255, 255, 255, 0.55);
  }
  .entry {
    display: flex;
    gap: 8px;
    margin-top: 6px;
  }
  input {
    flex: 1;
    min-width: 0;
    padding: 6px 10px;
    border: 0;
    border-radius: 8px;
    background: rgb(0 0 0 / 0.25);
    box-shadow: inset 0 1px 2px rgb(0 0 0 / 0.35);
    color: inherit;
    font: inherit;
    font-size: 13px;
  }
  input:focus-visible {
    outline: 2px solid rgb(255 255 255 / 0.5);
    outline-offset: 1px;
  }
  button {
    padding: 6px 14px;
    border: 0;
    border-radius: 8px;
    color: inherit;
    font: inherit;
    font-size: 13px;
  }
  button:disabled {
    opacity: 0.45;
  }
  .status {
    font-size: 12px;
    color: #9be8b0;
  }
  .status.error {
    color: #ffb4a8;
  }
</style>
