// Aktuelle Form des Halses (glassMerge.ts) für das echte Glas: PanelNeck setzt sie pro Bild,
// Dock.svelte schickt sie mit der Layout-Meldung an Rust (hyperglass zeichnet dieselbe Form).

import type { MergeScene } from "./glassMerge";

let current: MergeScene | null = null;

export function setNeckScene(scene: MergeScene | null) {
  current = scene;
}

export function neckScene(): MergeScene | null {
  return current;
}
