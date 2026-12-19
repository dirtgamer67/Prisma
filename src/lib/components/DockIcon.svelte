<script lang="ts">
  import type { DockItem } from "../types";

  interface Props {
    item: DockItem;
    icon: string | undefined;
    scale: number;
    shift: number;
    launching: boolean;
    /** Ein Panel über dem Balken ist offen: Namensschild nicht zeigen (läge sonst darüber). */
    quiet?: boolean;
    element?: HTMLButtonElement;
    onactivate: () => void;
    onmenu: (event: MouseEvent) => void;
    /** Maus kommt aufs Icon (true) oder geht (false) – für die Fenster-Vorschau. */
    onhover: (inside: boolean) => void;
  }

  let { item, icon, scale, shift, launching, quiet = false, element = $bindable(), onactivate, onmenu, onhover }: Props = $props();
</script>

<button
  bind:this={element}
  class="dock-icon"
  class:running={item.running}
  class:active={item.active}
  class:launching
  class:quiet
  aria-label={item.name}
  onclick={onactivate}
  onpointerenter={() => onhover(true)}
  onpointerleave={() => onhover(false)}
  oncontextmenu={(event) => {
    event.preventDefault();
    onmenu(event);
  }}
>
  <span class="visual" style:transform="translateX({shift}px) scale({scale})" style:--label-scale={scale}>
    <span class="label">{item.name}</span>
    {#if icon}
      <img src={icon} alt="" draggable="false" />
    {:else}
      <span class="placeholder">{item.name.slice(0, 1)}</span>
    {/if}
  </span>
  <span class="dot" style:transform="translateX({shift}px)"></span>
</button>

<style>
  .dock-icon {
    position: relative;
    width: var(--icon-size);
    height: var(--bar-height);
    padding: 0;
    border: none;
    background: none;
    cursor: default;
    outline: none;
  }
  .visual {
    position: absolute;
    left: 0;
    bottom: 10px;
    width: var(--icon-size);
    height: var(--icon-size);
    transform-origin: 50% 100%; /* von unten mittig wachsen */
    /* Kein CSS-Übergang: der Takt in dockMotion.ts animiert, synchron zum Glas. */
    will-change: transform;
  }
  img,
  .placeholder {
    width: 100%;
    height: 100%;
    filter: drop-shadow(0 2px 4px rgba(0, 0, 0, 0.35));
    user-select: none;
  }
  .placeholder {
    display: grid;
    place-items: center;
    border-radius: 12px;
    background: rgba(255, 255, 255, 0.2);
    color: var(--text);
    font-size: 22px;
    font-weight: 600;
  }
  .label {
    position: absolute;
    bottom: calc(100% + 6px);
    left: 50%;
    padding: 3px 8px;
    /* Glas-Optik wie die Panels (ohne Unschärfe: zu klein und bewegt sich mit dem Icon). */
    border-radius: calc(var(--panel-radius) / 2.4);
    background: color-mix(in srgb, var(--panel-bg), rgb(16 16 22) 45%);
    box-shadow: var(--lg-rim);
    color: var(--text);
    font-size: 11px;
    white-space: nowrap;
    transform: translateX(-50%) scale(calc(1 / var(--label-scale, 1)));
    opacity: 0;
    pointer-events: none;
    transition: opacity 120ms ease;
  }
  .dock-icon:not(.quiet):hover .label {
    opacity: 1;
  }
  .dock-icon:active .visual img {
    filter: drop-shadow(0 2px 4px rgba(0, 0, 0, 0.35)) brightness(0.75);
  }
  .dot {
    position: absolute;
    left: calc(50% - 2px);
    bottom: 3px;
    width: 4px;
    height: 4px;
    border-radius: 2px;
    background: rgba(255, 255, 255, 0.85);
    box-shadow: 0 0 4px rgba(255, 255, 255, 0.6);
    opacity: 0;
    transition:
      opacity 150ms ease,
      width 150ms ease,
      left 150ms ease;
  }
  .running .dot {
    opacity: 1;
  }
  .active .dot {
    left: calc(50% - 6px);
    width: 12px;
    background: #fff;
  }
  .launching .visual {
    animation: bounce 0.6s ease-in-out 2;
  }
  @keyframes bounce {
    50% {
      translate: 0 -14px;
    }
  }
</style>
