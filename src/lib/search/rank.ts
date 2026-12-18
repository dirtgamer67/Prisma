// Wie gut passt ein Name zum Suchtext? Höher = besser, null = passt nicht.

function normalize(text: string): string {
  return text.toLowerCase().normalize("NFD").replace(/[\u0300-\u036f]/g, "");
}

export function score(name: string, query: string): number | null {
  const text = normalize(name);
  const q = normalize(query.trim());
  if (!q) return null;
  if (text === q) return 1000;
  if (text.startsWith(q)) return 900 - (text.length - q.length);
  const words = text.split(/[\s\-_.()]+/).filter(Boolean);
  if (words.some((w) => w.startsWith(q))) return 700 - text.indexOf(q);
  // Anfangsbuchstaben: „vsc“ → Visual Studio Code
  if (q.length >= 2 && words.map((w) => w[0]).join("").startsWith(q)) return 650;
  const index = text.indexOf(q);
  if (index >= 0) return 500 - index;
  // Buchstaben der Reihe nach, mit Lücken („ffx“ → Firefox); je dichter, desto besser.
  let pos = -1;
  let gaps = 0;
  for (const ch of q) {
    const next = text.indexOf(ch, pos + 1);
    if (next < 0) return null;
    if (pos >= 0) gaps += next - pos - 1;
    pos = next;
  }
  // Zu weit verstreut („fire“ in „File Explorer“) zählt nicht.
  return q.length >= 3 && gaps <= q.length + 1 ? 300 - gaps : null;
}

/** Die besten `limit` Einträge, beste zuerst; bei Gleichstand kürzere Namen vorn. */
export function best<T>(items: T[], query: string, nameOf: (item: T) => string, limit: number): T[] {
  return items
    .map((item) => ({ item, value: score(nameOf(item), query) }))
    .filter((x): x is { item: T; value: number } => x.value !== null)
    .sort((a, b) => b.value - a.value || nameOf(a.item).length - nameOf(b.item).length)
    .slice(0, limit)
    .map((x) => x.item);
}
