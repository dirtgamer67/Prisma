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
  /** Fenster-Handles (leer, wenn die App nicht läuft). */
  windows: number[];
}

/** Position des Balkens in CSS-Pixeln. */
export interface BarRect {
  x: number;
  y: number;
  width: number;
  height: number;
}

/** Ein Fenster in der Vorschau (vom Rust-Kern). */
export interface WindowPreview {
  hwnd: number;
  title: string;
  width: number;
  height: number;
}

/** Wohin die Live-Miniatur eines Fensters soll (CSS-Pixel im Dock-Fenster). */
export interface ThumbRect extends BarRect {
  hwnd: number;
}

/** Was gerade spielt (aus der Windows-Medienschnittstelle, siehe src-tauri/src/media_info.rs). */
export interface MediaInfo {
  source: string;
  title: string;
  artist: string;
  album: string;
  playing: boolean;
  /** Position in ms zum Zeitpunkt `positionAtMs` (Unix-ms), falls bekannt. */
  positionMs: number | null;
  positionAtMs: number | null;
  durationMs: number | null;
  canNext: boolean;
  canPrevious: boolean;
  /** Cover als data-URL. */
  cover: string | null;
  /** YouTube-Video-ID (nur über die Firefox-Erweiterung). */
  videoId: string | null;
  /** Zufallsmix an? null = unbekannt (nicht schaltbar). */
  shuffle: boolean | null;
  /** Wiederholen-Modus; null = unbekannt (nicht schaltbar). */
  repeat: "NONE" | "ALL" | "ONE" | null;
  /** Passendes Musikvideo, falls die Erweiterung eins gefunden hat. */
  musicVideoId: string | null;
  /** Musikvideo des nächsten Lieds (zum Vorladen). */
  nextMusicVideoId: string | null;
}

/** "shuffle"/"repeat" gehen nur über die Firefox-Erweiterung (siehe MediaInfo.shuffle). */
export type MediaAction = "toggle" | "next" | "previous" | "shuffle" | "repeat";

/** Ein Lied der YT-Music-Warteschlange (siehe src-tauri/src/queue.rs). */
export interface QueueItem {
  videoId: string;
  title: string;
  artist: string;
  /** Kleines Cover (https, YouTube/Google). */
  thumbnail: string | null;
  /** Läuft gerade. */
  current: boolean;
}

/** Songtext von lrclib.net (siehe src-tauri/src/lyrics.rs). */
export interface Lyrics {
  /** LRC-Text mit Zeitstempeln. */
  synced: string | null;
  plain: string | null;
  instrumental: boolean;
  /** Woher der Text stammt, z. B. "lrclib.net" oder "YouTube Music". */
  source: string;
}

/** Gesamtlautstärke des Standard-Ausgabegeräts (Kontrollzentrum). */
export interface MasterVolume {
  /** 0 bis 1 */
  volume: number;
  muted: boolean;
}

/** Lautstärke einer App (alle ihre Ton-Sitzungen zusammen). */
export interface AppVolume {
  id: string;
  name: string;
  /** Pfad der .exe für das Icon; null bei Systemklängen. */
  path: string | null;
  volume: number;
  muted: boolean;
}

export interface NetworkState {
  kind: "wlan" | "ethernet" | "mobile" | "none";
  /** WLAN-Name */
  name: string | null;
  /** Signalbalken 0–5 */
  signal: number | null;
  internet: boolean;
  /** WLAN-Funk an? null = kein Adapter */
  wifiOn: boolean | null;
  bluetoothOn: boolean | null;
}

/** Eintrag der Schnellsuche (App aus dem Startmenü oder Datei). */
export interface SearchEntry {
  name: string;
  path: string;
  kind: "app" | "file";
  folder: string | null;
}

/** WLAN-Netz in der Nähe (Liste im Kontrollzentrum). */
export interface WifiNetwork {
  ssid: string;
  /** 0–4 */
  signal: number;
  secured: boolean;
  connected: boolean;
}
export type ConnectOutcome = "connected" | "needsPassword" | "failed";

/** Bluetooth-Gerät: gekoppelt oder in der Nähe. */
export interface BtDevice {
  id: string;
  name: string;
  paired: boolean;
  connected: boolean;
}

/** Ein Tray-Icon (Infobereich), siehe tray_data.rs. */
export interface TrayItem {
  id: string;
  tip: string;
  icon: string;
  /** In Windows angeheftet → direkt im Dock, sonst im Überlauf „^“. */
  promoted: boolean;
}
