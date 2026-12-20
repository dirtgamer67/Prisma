// Musikvideos, die YouTube nicht einbetten lässt (Fehler 101/150, gelöscht, privat).
// Gemeinsam für beide Player-Plätze (MusicVideo) und die Auswahl im Musik-Modus (MusicScene):
// so kommt nach einem Fehler das nächste passende Video dran statt gar keins.
const MAX_REMEMBERED = 100;

const state = $state<{ ids: string[] }>({ ids: [] });

export function markVideoFailed(id: string): void {
  if (!state.ids.includes(id)) state.ids = [...state.ids.slice(-(MAX_REMEMBERED - 1)), id];
}

/** Reaktiv: in $derived/$effect gelesen, rechnet es nach einem neuen Fehler neu. */
export function videoFailed(id: string | null | undefined): boolean {
  return !!id && state.ids.includes(id);
}

/** Erstes Video der Liste, das nicht schon gescheitert ist. */
export function firstWorking(ids: readonly string[]): string | null {
  return ids.find((id) => !state.ids.includes(id)) ?? null;
}
