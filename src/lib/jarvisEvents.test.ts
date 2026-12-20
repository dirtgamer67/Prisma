import { describe, expect, it } from "vitest";
import { applyJarvisEvent, disconnectedJarvis, initialJarvis, wantsPanel } from "./jarvisEvents";

const run = (...events: [string, ...unknown[]][]) =>
  events.reduce((view, [name, ...args]) => applyJarvisEvent(view, { name, args }), initialJarvis());

describe("Jarvis-Stand", () => {
  it("Zustand mit eigenem oder Standardtext, Unbekanntes ändert nichts", () => {
    expect(run(["zustand", "denkt", ""]).status).toBe("Einen Moment …");
    expect(run(["zustand", "versteht", "Hör zu"]).status).toBe("Hör zu");
    expect(run(["zustand", "quatsch"]).zustand).toBe("aus");
  });

  it("Antwort wächst Stück für Stück und ist danach fertig", () => {
    const view = run(["du", "wie spät ist es"], ["antwortStart"], ["antwortTeil", "Es ist"], ["antwortTeil", "15 Uhr."], ["antwortEnde"]);
    expect(view.du).toBe("wie spät ist es");
    expect(view.antwort).toBe("Es ist 15 Uhr.");
    expect(view.fertig).toBe(true);
  });

  it("Rückfrage öffnet das Panel und verschwindet mit frageEnde", () => {
    const asked = run(["zustand", "bereit"], ["frage", "Soll ich die Mail senden?"]);
    expect(wantsPanel(asked)).toBe(true);
    expect(applyJarvisEvent(asked, { name: "frageEnde", args: [] }).frage).toBeNull();
    expect(wantsPanel(run(["zustand", "bereit"]))).toBe(false);
  });

  it("nur gültige Farben; getrennt = aus, Farbe bleibt", () => {
    expect(run(["farbe", "#ff8800"]).farbe).toBe("#ff8800");
    expect(run(["farbe", "url(x)"]).farbe).toBe("#22d3ee");
    const off = disconnectedJarvis(run(["farbe", "#ff8800"], ["zustand", "spricht"]));
    expect(off.zustand).toBe("aus");
    expect(off.farbe).toBe("#ff8800");
  });
});
