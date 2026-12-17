import { afterEach, beforeEach, describe, expect, it, vi } from "vitest";
import { createPreviewHover } from "./previewHover";

describe("createPreviewHover", () => {
  let changes: (string | null)[];
  let hover: ReturnType<typeof createPreviewHover>;

  beforeEach(() => {
    vi.useFakeTimers();
    changes = [];
    hover = createPreviewHover({ openDelay: 400, closeDelay: 300, onChange: (p) => changes.push(p) });
  });
  afterEach(() => vi.useRealTimers());

  it("öffnet erst nach kurzem Verweilen", () => {
    hover.iconEnter("a", true);
    vi.advanceTimersByTime(399);
    expect(changes).toEqual([]);
    vi.advanceTimersByTime(1);
    expect(changes).toEqual(["a"]);
  });

  it("öffnet nicht, wenn die Maus vorher weiterzieht", () => {
    hover.iconEnter("a", true);
    vi.advanceTimersByTime(200);
    hover.iconLeave();
    vi.advanceTimersByTime(1000);
    expect(changes).toEqual([]);
  });

  it("wechselt bei offener Vorschau sofort zum nächsten Icon", () => {
    hover.iconEnter("a", true);
    vi.advanceTimersByTime(400);
    hover.iconLeave();
    hover.iconEnter("b", true);
    expect(changes).toEqual(["a", "b"]);
  });

  it("bleibt offen, wenn die Maus vom Icon zur Vorschau wandert", () => {
    hover.iconEnter("a", true);
    vi.advanceTimersByTime(400);
    hover.iconLeave();
    vi.advanceTimersByTime(200);
    hover.panelEnter();
    vi.advanceTimersByTime(1000);
    expect(hover.current).toBe("a");
    hover.panelLeave();
    vi.advanceTimersByTime(300);
    expect(changes).toEqual(["a", null]);
  });

  it("schließt bei Apps ohne Fenster", () => {
    hover.iconEnter("a", true);
    vi.advanceTimersByTime(400);
    hover.iconEnter("b", false);
    vi.advanceTimersByTime(300);
    expect(changes).toEqual(["a", null]);
  });
});
