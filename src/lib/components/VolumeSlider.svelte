<script lang="ts">
  // Schieberegler 0–1 im Glas-Stil. Beim Ziehen gedrosselt (throttle.ts), beim
  // Loslassen kommt der letzte Wert sicher an. Pfeiltasten gehen auch (natives range).
  import { throttle } from "../throttle";

  interface Props {
    value: number;
    label: string;
    disabled?: boolean;
    onchange: (value: number) => void;
  }
  let { value, label, disabled = false, onchange }: Props = $props();

  let dragging = $state<number | null>(null);
  const shown = $derived(dragging ?? value);
  const send = throttle((v: number) => onchange(v), 40);

  function oninput(event: Event) {
    dragging = Number((event.currentTarget as HTMLInputElement).value) / 100;
    send(dragging);
  }
  function release() {
    send.flush();
    dragging = null;
  }
</script>

<input
  type="range"
  min="0"
  max="100"
  step="1"
  value={Math.round(shown * 100)}
  aria-label={label}
  {disabled}
  style:--fill="{shown * 100}%"
  {oninput}
  onchange={release}
  onpointerup={release}
/>

<style>
  input {
    flex: 1;
    min-width: 0;
    height: 18px;
    margin: 0;
    background: transparent;
    appearance: none;
    -webkit-appearance: none;
    cursor: default;
  }
  input::-webkit-slider-runnable-track {
    height: 4px;
    border-radius: 2px;
    background: linear-gradient(90deg, var(--accent, #6cb4ff) var(--fill), rgba(255, 255, 255, 0.18) var(--fill));
  }
  input::-webkit-slider-thumb {
    -webkit-appearance: none;
    width: 14px;
    height: 14px;
    margin-top: -5px;
    border-radius: 50%;
    background: #fff;
    box-shadow: 0 0 0 3px color-mix(in srgb, var(--accent, #6cb4ff) 45%, transparent);
  }
  input:disabled {
    opacity: 0.4;
  }
</style>
