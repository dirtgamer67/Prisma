<script lang="ts">
  // Songtext im Musik-Modus im Karaoke-Stil: Die Zeile schwebt Wort für Wort herein
  // (blass), dann leuchtet jedes Wort (Japanisch: jedes Zeichen) nacheinander hell auf –
  // verteilt über die Zeit bis zur nächsten Zeile. Darunter klein die nächste Zeile.
  // Alles reine CSS-Animationen: kein Timer pro Wort.
  import { untrack } from "svelte";
  import { fade, fly } from "svelte/transition";
  import { singDuration, splitLyric } from "$lib/lyricWords";
  import type { LyricLine } from "$lib/lyrics";
  import { positionAt } from "$lib/mediaClock";
  import type { MediaInfo } from "$lib/types";

  interface Props {
    lines: LyricLine[];
    /** Index der gesungenen Zeile, -1 = noch keine. */
    index: number;
    media: MediaInfo | null;
  }
  let { lines, index, media }: Props = $props();

  /** Versatz beim Hereinschweben pro Wort und höchstens insgesamt (s). */
  const ENTER_STAGGER_S = 0.03;
  const ENTER_MAX_S = 0.45;

  const current = $derived(index >= 0 ? lines[index] : undefined);
  const next = $derived(lines[index + 1]);
  const playing = $derived(media?.playing ?? false);

  // Einmal pro Zeile berechnet. Kommt die Zeile erst mitten im Gesang (Sprung, Start),
  // wird die schon vergangene Zeit als negative Verzögerung abgezogen.
  const words = $derived.by(() => {
    if (!current?.text.trim()) return [];
    const tokens = splitLyric(current.text);
    const chars = tokens.reduce((sum, t) => sum + (t.space ? 0 : Array.from(t.text).length), 0);
    const singMs = singDuration(next ? next.timeMs - current.timeMs : null, chars);
    const position = untrack(() => (media ? positionAt(media, Date.now()) : null));
    const elapsedMs = position === null ? 0 : Math.max(0, position - current.timeMs);
    let visible = 0;
    return tokens.map((token) => ({
      ...token,
      enter: token.space ? 0 : Math.min(visible++ * ENTER_STAGGER_S, ENTER_MAX_S),
      at: (token.start * singMs - elapsedMs) / 1000,
      duration: Math.max(0.12, (token.share * singMs) / 1000),
    }));
  });
</script>

<div class="lyrics" class:paused={!playing}>
  {#key index}
    {#if words.length > 0}
      <p class="line" out:fly={{ y: -50, duration: 380, opacity: 0 }}>
        {#each words as word, i (i)}
          {#if word.space}{word.text}{:else}<span
              class="word"
              style:--enter="{word.enter}s"
              style:--at="{word.at}s"
              style:--dur="{word.duration}s">{word.text}</span
            >{/if}
        {/each}
      </p>
    {/if}
  {/key}
  {#key next?.timeMs}
    {#if next?.text.trim()}
      <p class="next" in:fade={{ duration: 450, delay: 200 }} out:fade={{ duration: 150 }}>
        {next.text}
      </p>
    {/if}
  {/key}
</div>

<style>
  .lyrics {
    position: absolute;
    top: 55%;
    left: 50%;
    width: min(74vw, 1500px);
    transform: translate(-50%, -50%);
    display: grid;
    justify-items: center;
    row-gap: 2.4vh;
    pointer-events: none;
  }

  /* Alte und neue Zeile liegen beim Wechsel übereinander (gleiche Rasterzelle). */
  .line {
    grid-area: 1 / 1;
    margin: 0;
    text-align: center;
    text-wrap: balance;
    font:
      800 7vh / 1.18 "Segoe UI Variable Display",
      "Segoe UI",
      "Yu Gothic UI",
      Meiryo,
      sans-serif;
    letter-spacing: -0.01em;
  }

  .word {
    display: inline-block;
    color: rgb(255 255 255 / 0.55);
    text-shadow: 0 0.3vh 1vh rgb(0 0 0 / 0.65);
    animation:
      enter 0.6s cubic-bezier(0.2, 0.8, 0.2, 1) var(--enter) both,
      sing var(--dur) linear var(--at) both;
  }

  /* Pause: das Aufleuchten hält an, das Hereinschweben läuft fertig. */
  .paused .word {
    animation-play-state: running, paused;
  }

  @keyframes enter {
    from {
      opacity: 0;
      transform: translateY(0.45em) scale(0.9);
      filter: blur(0.2em);
    }
    to {
      opacity: 1;
      transform: none;
      filter: none;
    }
  }

  @keyframes sing {
    from {
      color: rgb(255 255 255 / 0.55);
    }
    to {
      color: #fff;
      text-shadow:
        0 0.3vh 1vh rgb(0 0 0 / 0.65),
        0 0 0.5vh color-mix(in srgb, var(--accent) 55%, white),
        0 0 3vh var(--accent);
    }
  }

  .next {
    grid-area: 2 / 1;
    margin: 0;
    text-align: center;
    text-wrap: balance;
    font:
      600 3.1vh / 1.2 "Segoe UI Variable Display",
      "Segoe UI",
      "Yu Gothic UI",
      Meiryo,
      sans-serif;
    color: rgb(255 255 255 / 0.5);
    text-shadow: 0 0.2vh 0.8vh rgb(0 0 0 / 0.6);
  }
</style>
