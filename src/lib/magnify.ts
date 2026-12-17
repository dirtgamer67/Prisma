// Hover-Vergrößerung wie bei macOS – reine Rechnung, ohne DOM, damit sie testbar ist.

export interface MagnifyOptions {
  /** Grundgröße eines Icons in px. */
  baseSize: number;
  /** Maximale Vergrößerung direkt unter der Maus (1.6 = 160 %). */
  maxScale: number;
  /** Bis zu dieser Entfernung (px) wirkt die Vergrößerung. */
  range: number;
}

export const DEFAULT_MAGNIFY: MagnifyOptions = { baseSize: 48, maxScale: 1.6, range: 150 };

export interface IconTransform {
  scale: number;
  /** Verschiebung nach links/rechts in px, damit Nachbarn Platz machen. */
  shift: number;
}

/** Vergrößerung abhängig vom Abstand zur Maus: weiche Kosinus-Kurve. */
export function scaleAt(distance: number, options: MagnifyOptions): number {
  const d = Math.abs(distance);
  if (d >= options.range) return 1;
  const closeness = (1 + Math.cos((Math.PI * d) / options.range)) / 2; // 1 = direkt drunter, 0 = Rand
  return 1 + (options.maxScale - 1) * closeness;
}

/**
 * @param centers   Mittelpunkte der Icons (ohne Vergrößerung) in px
 * @param pointerX  Mausposition in px, oder null wenn die Maus nicht über dem Dock ist
 */
export function magnify(
  centers: number[],
  pointerX: number | null,
  options: MagnifyOptions = DEFAULT_MAGNIFY,
): IconTransform[] {
  if (pointerX === null) return centers.map(() => ({ scale: 1, shift: 0 }));

  const scales = centers.map((center) => scaleAt(center - pointerX, options));
  const extra = scales.map((scale) => options.baseSize * (scale - 1)); // zusätzliche Breite
  const total = extra.reduce((sum, value) => sum + value, 0);

  // Die Reihe wächst gleichmäßig nach links und rechts, damit das Dock mittig bleibt.
  let before = 0;
  return scales.map((scale, i) => {
    const shift = before + extra[i] / 2 - total / 2;
    before += extra[i];
    return { scale, shift };
  });
}

/**
 * Schwächt die Vergrößerung ab: 0 = aus, 1 = voll. So wachsen/schrumpfen die Icons
 * beim Betreten/Verlassen weich – ohne CSS-Übergang (der würde dem Glas davonlaufen).
 */
export function withStrength(transforms: IconTransform[], strength: number): IconTransform[] {
  return transforms.map(({ scale, shift }) => ({ scale: 1 + (scale - 1) * strength, shift: shift * strength }));
}
