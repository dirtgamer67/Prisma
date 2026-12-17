import type { DockItem, PinnedApp, RunningState } from "./types";

/** Windows-Pfade vergleichbar machen (wie paths::normalize in Rust). */
export function normalizePath(path: string): string {
  return path.trim().replaceAll("/", "\\").toLowerCase();
}

/**
 * Baut die Dock-Einträge: zuerst die angepinnten Apps in ihrer Reihenfolge,
 * dann laufende Apps, die nicht angepinnt sind.
 */
export function buildDockItems(
  pinned: PinnedApp[],
  running: RunningState,
): { pinned: DockItem[]; others: DockItem[] } {
  const runningByPath = new Map(running.apps.map((app) => [normalizePath(app.path), app]));
  const active = running.activePath ? normalizePath(running.activePath) : null;

  const pinnedItems = pinned.map((app) => {
    const key = normalizePath(app.path);
    return {
      path: app.path,
      name: app.name,
      pinned: true,
      running: runningByPath.has(key),
      active: key === active,
      windows: runningByPath.get(key)?.windows ?? [],
    };
  });

  const pinnedKeys = new Set(pinned.map((app) => normalizePath(app.path)));
  const others = running.apps
    .filter((app) => !pinnedKeys.has(normalizePath(app.path)))
    .map((app) => ({
      path: app.path,
      name: app.name,
      pinned: false,
      running: true,
      active: normalizePath(app.path) === active,
      windows: app.windows,
    }));

  return { pinned: pinnedItems, others };
}
