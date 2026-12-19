<script lang="ts">
  // Eine Zeile mit Text und Schalter.
  let { label, hint, checked, onchange }: { label: string; hint?: string; checked: boolean; onchange: (value: boolean) => void } =
    $props();
</script>

<label class="row lg-chip">
  <span class="text">
    <span class="label">{label}</span>
    {#if hint}<span class="hint">{hint}</span>{/if}
  </span>
  <input class="lg-switch" type="checkbox" role="switch" {checked} onchange={(event) => onchange(event.currentTarget.checked)} />
</label>

<style>
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 12px 14px;
    border-radius: 10px; /* Glas: Klasse lg-chip, Schalter lg-switch (styles/material.css) */
  }
  .text {
    display: flex;
    flex-direction: column;
    gap: 2px;
  }
  .label {
    font-size: 14px;
  }
  .hint {
    font-size: 12px;
    color: rgba(255, 255, 255, 0.55);
  }
</style>
