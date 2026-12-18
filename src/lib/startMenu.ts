// „Alle Apps“ im Startmenü: nach Anfangsbuchstaben gruppiert (Ä → A, Zahlen/Zeichen → #).

export interface LetterGroup<T> {
  letter: string;
  items: T[];
}

export function letterOf(name: string): string {
  const first = name.trim().normalize("NFD").charAt(0).toUpperCase();
  return /[A-Z]/.test(first) ? first : "#";
}

export function groupByLetter<T>(items: T[], nameOf: (item: T) => string): LetterGroup<T>[] {
  const sorted = [...items].sort((a, b) => nameOf(a).localeCompare(nameOf(b), "de", { sensitivity: "base" }));
  const groups: LetterGroup<T>[] = [];
  for (const item of sorted) {
    const letter = letterOf(nameOf(item));
    const group = groups.find((g) => g.letter === letter);
    if (group) group.items.push(item);
    else groups.push({ letter, items: [item] });
  }
  // # zuerst (wie im Windows-Startmenü), dann A–Z
  return groups.sort((a, b) => (a.letter === "#" ? -1 : b.letter === "#" ? 1 : a.letter.localeCompare(b.letter)));
}
