<script lang="ts">
  // Eine Zeile mit Text und Schalter.
  let { label, hint, checked, onchange }: { label: string; hint?: string; checked: boolean; onchange: (value: boolean) => void } =
    $props();
</script>

<label class="row">
  <span class="text">
    <span class="label">{label}</span>
    {#if hint}<span class="hint">{hint}</span>{/if}
  </span>
  <input type="checkbox" role="switch" {checked} onchange={(event) => onchange(event.currentTarget.checked)} />
</label>

<style>
  .row {
    display: flex;
    align-items: center;
    justify-content: space-between;
    gap: 16px;
    padding: 12px 14px;
    border-radius: 10px;
    background: rgba(255, 255, 255, 0.05);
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
  input {
    appearance: none;
    position: relative;
    flex: none;
    width: 40px;
    height: 22px;
    margin: 0;
    border-radius: 11px;
    background: rgba(255, 255, 255, 0.18);
    transition: background 0.15s ease;
  }
  input::after {
    content: "";
    position: absolute;
    top: 3px;
    left: 3px;
    width: 16px;
    height: 16px;
    border-radius: 50%;
    background: #fff;
    transition: transform 0.15s ease;
  }
  input:checked {
    background: #5b8cff;
  }
  input:checked::after {
    transform: translateX(18px);
  }
</style>
