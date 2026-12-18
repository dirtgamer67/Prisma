// Akzentfarbe aus dem Albumcover: kräftige, mittelhelle Pixel zählen mehr,
// damit nicht ein grauer oder schwarzer Rand die Farbe bestimmt.

export interface Rgb {
  r: number;
  g: number;
  b: number;
}

/** Farbe aus RGBA-Pixeldaten (z. B. von einem 24×24-Canvas). null, wenn alles grau ist. */
export function accentFromPixels(data: ArrayLike<number>): Rgb | null {
  let r = 0;
  let g = 0;
  let b = 0;
  let weight = 0;
  for (let i = 0; i + 3 < data.length; i += 4) {
    const [pr, pg, pb, alpha] = [data[i], data[i + 1], data[i + 2], data[i + 3]];
    if (alpha < 128) continue;
    const max = Math.max(pr, pg, pb);
    const min = Math.min(pr, pg, pb);
    const saturation = max === 0 ? 0 : (max - min) / max;
    const lightness = (max + min) / 510;
    // Kräftig und weder fast schwarz noch fast weiß → hohes Gewicht.
    const w = saturation * saturation * (1 - Math.abs(lightness - 0.5) * 2);
    r += pr * w;
    g += pg * w;
    b += pb * w;
    weight += w;
  }
  if (weight < 0.5) return null;
  return { r: Math.round(r / weight), g: Math.round(g / weight), b: Math.round(b / weight) };
}

/** Cover laden, klein zeichnen und die Akzentfarbe bestimmen. */
export async function accentFromImage(src: string): Promise<Rgb | null> {
  const image = new Image();
  image.src = src;
  await image.decode();
  const canvas = document.createElement("canvas");
  canvas.width = 24;
  canvas.height = 24;
  const context = canvas.getContext("2d");
  if (!context) return null;
  context.drawImage(image, 0, 0, 24, 24);
  return accentFromPixels(context.getImageData(0, 0, 24, 24).data);
}

/** Ab dieser relativen Helligkeit (0–1) ist Text auf dem dunklen Musik-Modus gut lesbar. */
export const MIN_TEXT_LUMINANCE = 0.4;

/** Relative Helligkeit nach WCAG (0 = schwarz, 1 = weiß). */
export function luminance({ r, g, b }: Rgb): number {
  const linear = (c: number) => {
    const s = c / 255;
    return s <= 0.03928 ? s / 12.92 : ((s + 0.055) / 1.055) ** 2.4;
  };
  return 0.2126 * linear(r) + 0.7152 * linear(g) + 0.0722 * linear(b);
}

/** Akzentfarbe für Text: so wenig Weiß beimischen wie nötig, bis sie gut lesbar ist. */
export function readable(color: Rgb, minLuminance = MIN_TEXT_LUMINANCE): Rgb {
  const mix = (amount: number): Rgb => ({
    r: Math.round(color.r + (255 - color.r) * amount),
    g: Math.round(color.g + (255 - color.g) * amount),
    b: Math.round(color.b + (255 - color.b) * amount),
  });
  for (let amount = 0; amount < 1; amount += 0.05) {
    const candidate = mix(amount);
    if (luminance(candidate) >= minLuminance) return candidate;
  }
  return { r: 255, g: 255, b: 255 };
}
