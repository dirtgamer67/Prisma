// Glas-Ziffern für die Uhr im Musik-Modus: Die Zeit wird als SVG-Text gesetzt – einmal als
// Maske (durch sie hindurch wird der Hintergrund weichgezeichnet = Glas-Körper) und einmal
// sichtbar für Lichtrand und Glanz. Beide nutzen dieselbe viewBox, liegen also deckungsgleich.

/** Höhe der viewBox; Schriftgröße = 100 Einheiten (= 30vh auf dem Bildschirm). */
export const VIEW_HEIGHT = 100;
/** Grundlinie: Bahnschrift-Ziffern sind ~70 % der Schriftgröße hoch. */
export const BASELINE = 86;
const DIGIT = 36; // gestauchte Ziffer (Bahnschrift, tabellarisch, ~0,62 × 0,58 em)
const NARROW = 18; // Doppelpunkt
const SIDE = 6; // Luft links/rechts für Lichtrand und Schatten

/** Breite des Texts in viewBox-Einheiten – die Glyphen werden genau darauf gestaucht (textLength). */
export function textWidth(text: string): number {
  let width = 0;
  for (const ch of text) width += /\d/.test(ch) ? DIGIT : NARROW;
  return width;
}

export function viewBox(text: string): { width: number; height: number } {
  return { width: textWidth(text) + SIDE * 2, height: VIEW_HEIGHT };
}

const escape = (text: string) => text.replace(/[&<>"]/g, (c) => `&#${c.charCodeAt(0)};`);

/** <text>-Element (ohne Füllung/Rand), für Maske und sichtbare Ebene gleich. */
export function textElement(text: string, attrs = ""): string {
  return `<text x="${SIDE}" y="${BASELINE}" textLength="${textWidth(text)}" lengthAdjust="spacingAndGlyphs" font-family="Bahnschrift, Segoe UI, sans-serif" font-weight="400" font-size="100"${attrs ? ` ${attrs}` : ""}>${escape(text)}</text>`;
}

/** Weiße Ziffern auf durchsichtigem Grund als data:-Adresse (auch für die Uhr-Brechung). */
export function maskData(text: string): string {
  const { width, height } = viewBox(text);
  const svg = `<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 ${width} ${height}">${textElement(text, 'fill="#fff"')}</svg>`;
  return `data:image/svg+xml,${encodeURIComponent(svg)}`;
}

/** Maske für CSS (`mask-image`). */
export function maskUrl(text: string): string {
  return `url("${maskData(text)}")`;
}
