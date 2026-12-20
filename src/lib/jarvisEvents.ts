// Stand von Jarvis (Sprachassistent) aus seinen Meldungen – reine Logik, getestet.
// Jarvis schickt dieselben Aufrufe, mit denen er sonst sein eigenes Fenster füllt
// (siehe src-tauri/src/jarvis_protocol.rs): zustand, du, antwortStart/-Teil/-Ende, frage, …

export type JarvisZustand = "aus" | "startet" | "bereit" | "versteht" | "denkt" | "spricht" | "stumm" | "fehler";

export interface JarvisView {
  zustand: JarvisZustand;
  /** Text unter der Kugel (Jarvis' eigener oder ein Standardtext). */
  status: string;
  /** Was Jarvis von dir verstanden hat. */
  du: string;
  /** Seine (wachsende) Antwort. */
  antwort: string;
  /** Rückfrage, auf die er ein Ja/Nein wartet. */
  frage: string | null;
  /** Kurze Meldung (z. B. Hinweis zum Mikrofon). */
  meldung: string;
  /** Akzentfarbe von Jarvis (#rrggbb). */
  farbe: string;
  /** Antwort ist fertig (danach geht das Panel nach einer Weile von selbst zu). */
  fertig: boolean;
}

export interface JarvisEvent {
  name: string;
  args: unknown[];
}

const STATUS: Record<JarvisZustand, string> = {
  aus: "Klick startet Jarvis",
  startet: "Jarvis startet …",
  bereit: "Bereit – sag „Jarvis“ oder klick",
  versteht: "Ich höre zu …",
  denkt: "Einen Moment …",
  spricht: "Jarvis spricht",
  stumm: "Mikrofon aus",
  fehler: "Da ist etwas schiefgegangen",
};
const KNOWN = Object.keys(STATUS) as JarvisZustand[];

export function initialJarvis(): JarvisView {
  return { zustand: "aus", status: STATUS.aus, du: "", antwort: "", frage: null, meldung: "", farbe: "#22d3ee", fertig: false };
}

const text = (value: unknown) => (typeof value === "string" ? value : "");

/** Neuer Stand nach einer Meldung (der alte bleibt unverändert). */
export function applyJarvisEvent(view: JarvisView, event: JarvisEvent): JarvisView {
  const [a, b] = event.args;
  switch (event.name) {
    case "zustand": {
      const zustand = KNOWN.includes(a as JarvisZustand) ? (a as JarvisZustand) : view.zustand;
      return { ...view, zustand, status: text(b) || STATUS[zustand] };
    }
    case "du":
      return { ...view, du: text(a), meldung: "" };
    case "antwortStart":
      return { ...view, antwort: "", fertig: false };
    case "antwortTeil":
      return { ...view, antwort: view.antwort ? `${view.antwort} ${text(a)}` : text(a), fertig: false };
    case "antwort":
      return { ...view, antwort: text(a), fertig: false };
    case "antwortEnde":
      return { ...view, fertig: true };
    case "frage":
      return { ...view, frage: text(a) || null };
    case "frageEnde":
      return { ...view, frage: null };
    case "meldung":
      return { ...view, meldung: text(a) };
    case "farbe":
      return /^#[0-9a-f]{6}$/i.test(text(a)) ? { ...view, farbe: text(a) } : view;
    default:
      return view;
  }
}

/** Verbindung weg = Jarvis beendet: zurück auf „aus“ (Farbe bleibt). */
export function disconnectedJarvis(view: JarvisView): JarvisView {
  return { ...initialJarvis(), farbe: view.farbe };
}

/** Soll das Panel von selbst aufgehen? (Jarvis hört zu, denkt, spricht oder fragt etwas.) */
export function wantsPanel(view: JarvisView): boolean {
  return view.frage !== null || view.zustand === "versteht" || view.zustand === "denkt" || view.zustand === "spricht";
}
