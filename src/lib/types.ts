// Datentypen, wie sie vom Rust-Kern kommen (siehe src-tauri/src/commands.rs).

export interface PinnedApp {
  name: string;
  path: string;
}

export interface RunningApp {
  path: string;
  name: string;
  /** Fenster-Handles, vorderstes zuerst. */
  windows: number[];
}

export interface RunningState {
  apps: RunningApp[];
  /** Pfad der App im Vordergrund, sonst null. */
  activePath: string | null;
}

export interface DockState {
  pinned: PinnedApp[];
  running: RunningState;
}

/** Ein Eintrag im Dock – angepinnt und/oder laufend. */
export interface DockItem {
  path: string;
  name: string;
  pinned: boolean;
  running: boolean;
  active: boolean;
}

/** Position des Balkens in CSS-Pixeln. */
export interface BarRect {
  x: number;
  y: number;
  width: number;
  height: number;
}
