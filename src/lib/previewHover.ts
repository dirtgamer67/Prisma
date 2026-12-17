// Wann geht die Fenster-Vorschau auf und zu? Reine Zeit-Logik, ohne Oberfläche –
// dadurch testbar (siehe previewHover.test.ts).
//
// - Maus bleibt kurz auf einem laufenden Icon → Vorschau öffnet sich.
// - Ist schon eine Vorschau offen, wechselt sie beim nächsten Icon sofort.
// - Maus verlässt Icon und Vorschau → kurz warten, dann schließen
//   (so kann man vom Icon hoch zur Vorschau fahren, ohne dass sie verschwindet).

export interface PreviewHoverOptions {
  openDelay: number;
  closeDelay: number;
  /** Wird mit dem Pfad der App gerufen, deren Vorschau jetzt offen ist (oder null). */
  onChange: (path: string | null) => void;
}

export const DEFAULT_PREVIEW_DELAYS = { openDelay: 450, closeDelay: 300 };

export function createPreviewHover({ openDelay, closeDelay, onChange }: PreviewHoverOptions) {
  let current: string | null = null;
  let timer: ReturnType<typeof setTimeout> | undefined;

  function set(path: string | null) {
    clearTimeout(timer);
    if (path === current) return;
    current = path;
    onChange(path);
  }
  function later(delay: number, action: () => void) {
    clearTimeout(timer);
    timer = setTimeout(action, delay);
  }

  return {
    /** Maus auf einem Icon. `canPreview`: App läuft und hat Fenster. */
    iconEnter(path: string, canPreview: boolean) {
      if (!canPreview) later(closeDelay, () => set(null));
      else if (current !== null) set(path);
      else later(openDelay, () => set(path));
    },
    iconLeave() {
      later(closeDelay, () => set(null));
    },
    panelEnter() {
      clearTimeout(timer);
    },
    panelLeave() {
      later(closeDelay, () => set(null));
    },
    /** Sofort schließen (z. B. nach einem Klick). */
    close() {
      set(null);
    },
    get current() {
      return current;
    },
  };
}
