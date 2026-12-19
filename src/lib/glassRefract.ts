// Randbrechung der Glas-Uhr im Musik-Modus (wie das echte Glas am Dock, hyperglass/render.rs):
// Aus der Form der Ziffern wird eine Verschiebungs-Karte für SVG `feDisplacementMap`. Am Rand
// jeder Ziffer zeigt sie nach außen – der Filter holt dort den Hintergrund von weiter draußen
// herein, wie eine dicke Glaslinse. Innen und außen bleibt sie neutral (128 = keine Verschiebung).

/** Weichzeichnung der Form in Karten-Pixeln: so breit wird die brechende Randzone. */
export const EDGE_BLUR = 6;

/**
 * Verschiebungs-Karte aus der (weichgezeichneten) Deckkraft der Form, Werte 0..1, Zeile für Zeile.
 * Rot = x, Grün = y; 128 = keine Verschiebung. Richtung: gegen das Gefälle der Deckkraft, also
 * nach außen; die stärkste Stelle bekommt den vollen Ausschlag.
 */
export function displacementMap(alpha: ArrayLike<number>, width: number, height: number): Uint8ClampedArray<ArrayBuffer> {
  const out = new Uint8ClampedArray(width * height * 4);
  const at = (x: number, y: number) => alpha[Math.min(height - 1, Math.max(0, y)) * width + Math.min(width - 1, Math.max(0, x))];
  const gx = new Float32Array(width * height);
  const gy = new Float32Array(width * height);
  let max = 0;
  for (let y = 0; y < height; y++) {
    for (let x = 0; x < width; x++) {
      const i = y * width + x;
      gx[i] = (at(x + 1, y) - at(x - 1, y)) / 2;
      gy[i] = (at(x, y + 1) - at(x, y - 1)) / 2;
      max = Math.max(max, Math.hypot(gx[i], gy[i]));
    }
  }
  for (let i = 0; i < width * height; i++) {
    // Nach außen = gegen das Gefälle; nur wo die Form ist (Deckkraft > 0), sonst neutral.
    const inside = alpha[i] > 0.02 ? 1 : 0;
    const vx = max > 0 ? (-gx[i] / max) * inside : 0;
    const vy = max > 0 ? (-gy[i] / max) * inside : 0;
    out[i * 4] = Math.round(128 + vx * 127);
    out[i * 4 + 1] = Math.round(128 + vy * 127);
    out[i * 4 + 2] = 128;
    out[i * 4 + 3] = 255;
  }
  return out;
}

/** Karte als PNG-Adresse aus einer Masken-Grafik (z. B. `maskUrl` aus glassDigits.ts). */
export async function refractionMapUrl(maskSvgUrl: string, width: number, height: number): Promise<string> {
  const image = new Image();
  image.src = maskSvgUrl;
  await image.decode();
  const canvas = document.createElement("canvas");
  canvas.width = width;
  canvas.height = height;
  const ctx = canvas.getContext("2d", { willReadFrequently: true });
  if (!ctx) throw new Error("Kein 2D-Kontext für die Uhr-Brechung");
  ctx.filter = `blur(${EDGE_BLUR}px)`;
  ctx.drawImage(image, 0, 0, width, height);
  const pixels = ctx.getImageData(0, 0, width, height).data;
  const alpha = new Float32Array(width * height);
  for (let i = 0; i < alpha.length; i++) alpha[i] = pixels[i * 4 + 3] / 255;
  ctx.filter = "none";
  ctx.putImageData(new ImageData(displacementMap(alpha, width, height), width, height), 0, 0);
  return canvas.toDataURL("image/png");
}
