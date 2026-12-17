// Brücke zum Rust-Kern. Alle Aufrufe laufen hier durch – so sieht man an einer
// Stelle, was die Oberfläche vom Kern will.

import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { error as logError } from "@tauri-apps/plugin-log";
import type { BarRect, DockState, PinnedApp, RunningState, ThumbRect, WindowPreview } from "./types";

export const getDockState = () => invoke<DockState>("get_dock_state");
export const getIcon = (path: string) => invoke<string>("get_icon", { path });
export const activateApp = (path: string) => invoke<void>("activate_app", { path });
export const quitApp = (path: string) => invoke<void>("quit_app", { path });
export const pinApp = (path: string) => invoke<PinnedApp[]>("pin_app", { path });
export const unpinApp = (path: string) => invoke<PinnedApp[]>("unpin_app", { path });
export const openStartMenu = () => invoke<void>("open_start_menu");
export const setDockLayout = (bar: BarRect, expanded: boolean, preview: BarRect | null) =>
  invoke<void>("set_dock_layout", { bar, expanded, preview });
export const describeWindows = (windows: number[]) => invoke<WindowPreview[]>("describe_windows", { windows });
export const showThumbnails = (rects: ThumbRect[]) => invoke<void>("show_thumbnails", { rects });
export const focusWindow = (hwnd: number) => invoke<void>("focus_window", { hwnd });
export const closeWindow = (hwnd: number) => invoke<void>("close_window", { hwnd });

/** Wird aufgerufen, sobald Apps starten, schließen oder der Vordergrund wechselt. */
export function onRunningAppsChanged(callback: (state: RunningState) => void): Promise<UnlistenFn> {
  return listen<RunningState>("running-apps-changed", (event) => callback(event.payload));
}

/** Wird gerufen, wenn das Dock seinen Hover-Zustand zurücksetzen soll (z. B. nach dem Spielmodus). */
export function onDockReset(callback: () => void): Promise<UnlistenFn> {
  return listen("dock-reset", () => callback());
}

/** Fehler nie verschlucken: in die Log-Datei schreiben (und in die Konsole). */
export function reportError(context: string, err: unknown): void {
  const message = `${context}: ${err instanceof Error ? err.message : String(err)}`;
  console.error(message);
  logError(`[Oberfläche] ${message}`).catch((logErr) => console.error("Log fehlgeschlagen", logErr));
}
