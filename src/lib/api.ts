// Brücke zum Rust-Kern. Alle Aufrufe laufen hier durch – so sieht man an einer
// Stelle, was die Oberfläche vom Kern will.

import type { MergeScene } from "./glassMerge";
import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { getCurrentWebviewWindow } from "@tauri-apps/api/webviewWindow";
import { error as logError, info as logInfoRaw } from "@tauri-apps/plugin-log";
import type { Theme } from "./theme";
import type {
  TrayItem,
  AppVolume,
  BarRect,
  BtDevice,
  ConnectOutcome,
  WifiNetwork,
  SearchEntry,
  MasterVolume,
  NetworkState,
  DockState,
  MediaAction,
  Lyrics,
  MediaInfo,
  PinnedApp,
  QueueItem,
  RunningState,
  ThumbRect,
  WindowPreview,
} from "./types";

export const getDockState = () => invoke<DockState>("get_dock_state");
export const getIcon = (path: string) => invoke<string>("get_icon", { path });
export const activateApp = (path: string) => invoke<void>("activate_app", { path });
export const launchNew = (path: string) => invoke<void>("launch_new", { path });
export const showInFolder = (path: string) => invoke<void>("show_in_folder", { path });
export const quitApp = (path: string) => invoke<void>("quit_app", { path });
export const pinApp = (path: string) => invoke<PinnedApp[]>("pin_app", { path });
export const unpinApp = (path: string) => invoke<PinnedApp[]>("unpin_app", { path });
export const openStartMenu = () => invoke<void>("open_start_menu");
/** Fensterform = Glas-Panel mit runden Ecken (Suche, Startmenü; window_glass.rs). */
export const setGlassShape = (rect: BarRect) => invoke<void>("set_glass_shape", { rect });

/** `glass`: nur während einer Panel-Animation – wo das Glas gerade hin soll (sonst wie `panels`).
 *  `neck`: Hals zwischen Panel und Balken in diesem Bild (glassMerge.ts) – das echte Glas
 *  zeichnet dieselbe verschmolzene Form. */
export const setDockLayout = (
  bar: BarRect,
  expanded: boolean,
  panels: BarRect[],
  glass: BarRect[] | null = null,
  neck: MergeScene | null = null,
) => invoke<void>("set_dock_layout", { bar, expanded, panels, glass, neck });
export const describeWindows = (windows: number[]) => invoke<WindowPreview[]>("describe_windows", { windows });
export const showThumbnails = (rects: ThumbRect[]) => invoke<void>("show_thumbnails", { rects });
export const focusWindow = (hwnd: number) => invoke<void>("focus_window", { hwnd });
export const closeWindow = (hwnd: number) => invoke<void>("close_window", { hwnd });
export const getMedia = () => invoke<MediaInfo | null>("get_media");
export const mediaControl = (action: MediaAction) => invoke<void>("media_control", { action });
export const mediaSeek = (positionMs: number) =>
  invoke<void>("media_seek", { positionMs: Math.max(0, Math.round(positionMs)) });
export const getLyrics = (media: MediaInfo) =>
  invoke<Lyrics | null>("get_lyrics", {
    artist: media.artist,
    title: media.title,
    album: media.album,
    durationMs: media.durationMs,
    videoId: media.videoId,
  });

/** Wird aufgerufen, wenn sich Titel, Status oder Position der Wiedergabe ändern. */
export function onMediaChanged(callback: (media: MediaInfo | null) => void): Promise<UnlistenFn> {
  return listen<MediaInfo | null>("media-changed", (event) => callback(event.payload));
}

/** Musikvideo-Fenster hinter den Desktop-Icons zeigen/verstecken. */
export const setVideoVisible = (visible: boolean) => invoke<void>("set_video_visible", { visible });

/** Video-Knopf: Musikvideo als Desktop-Hintergrund an/aus (wird in settings.json gemerkt). */
export const getMusicVideoEnabled = () => invoke<boolean>("get_music_video_enabled");
export const setMusicVideoEnabled = (enabled: boolean) => invoke<void>("set_music_video_enabled", { enabled });
export function onMusicVideoEnabled(callback: (enabled: boolean) => void): Promise<UnlistenFn> {
  return listen<boolean>("music-video-enabled", (event) => callback(event.payload));
}
/** Musik-Pegel (0..1), ~30-mal pro Sekunde – nur im Video-Fenster, solange es sichtbar ist. */
export interface AudioLevels {
  bass: number;
  mid: number;
  high: number;
}
export function onAudioLevels(callback: (levels: AudioLevels) => void): Promise<UnlistenFn> {
  return listen<AudioLevels>("audio-levels", (event) => callback(event.payload));
}
export const getLyricsOffsets = () => invoke<Record<string, number>>("get_lyrics_offsets");
export const setLyricsOffset = (key: string, offsetMs: number) =>
  invoke<number>("set_lyrics_offset", { key, offsetMs: Math.round(offsetMs) });
export function onLyricsOffsets(callback: (offsets: Record<string, number>) => void): Promise<UnlistenFn> {
  return listen<Record<string, number>>("lyrics-offsets", (event) => callback(event.payload));
}
export const getLyricsVisible = () => invoke<boolean>("get_lyrics_visible");
export const setLyricsVisible = (visible: boolean) => invoke<void>("set_lyrics_visible", { visible });
export function onLyricsVisible(callback: (visible: boolean) => void): Promise<UnlistenFn> {
  return listen<boolean>("lyrics-visible", (event) => callback(event.payload));
}

/** Spielmodus an/aus: das Musikvideo pausiert dann. */
// Warteschlange von YT Music (über die Firefox-Erweiterung) für den Musik-Modus.
export const getQueue = () => invoke<QueueItem[]>("get_queue");
export function onQueueChanged(callback: (items: QueueItem[]) => void): Promise<UnlistenFn> {
  return listen<QueueItem[]>("queue-changed", (event) => callback(event.payload));
}

export function onGameMode(callback: (active: boolean) => void): Promise<UnlistenFn> {
  return listen<boolean>("game-mode", (event) => callback(event.payload));
}

/** Wird aufgerufen, sobald Apps starten, schließen oder der Vordergrund wechselt. */
export function onRunningAppsChanged(callback: (state: RunningState) => void): Promise<UnlistenFn> {
  return listen<RunningState>("running-apps-changed", (event) => callback(event.payload));
}

/** Wird gerufen, wenn das Dock seinen Hover-Zustand zurücksetzen soll (z. B. nach dem Spielmodus). */
export function onDockReset(callback: () => void): Promise<UnlistenFn> {
  return listen("dock-reset", () => callback());
}

/** Wichtige Ereignisse (z. B. Messwerte des Video-Syncs) in die Log-Datei. */
export function logInfo(message: string): void {
  logInfoRaw(`[Oberfläche] ${message}`).catch((err) => console.error("Log fehlgeschlagen", err));
}

/** Fehler nie verschlucken: in die Log-Datei schreiben (und in die Konsole). */
export function reportError(context: string, err: unknown): void {
  const message = `${context}: ${err instanceof Error ? err.message : String(err)}`;
  console.error(message);
  logError(`[Oberfläche] ${message}`).catch((logErr) => console.error("Log fehlgeschlagen", logErr));
}

// --- Kontrollzentrum (Etappe 5) ---
export const getMasterVolume = () => invoke<MasterVolume>("get_master_volume");
export const setMasterVolume = (change: { volume?: number; muted?: boolean }) =>
  invoke<MasterVolume>("set_master_volume", { volume: change.volume ?? null, muted: change.muted ?? null });
export function onMasterVolume(callback: (master: MasterVolume) => void): Promise<UnlistenFn> {
  return listen<MasterVolume>("master-volume", (event) => callback(event.payload));
}
export const getAppVolumes = () => invoke<AppVolume[]>("get_app_volumes");
export const setAppVolume = (id: string, change: { volume?: number; muted?: boolean }) =>
  invoke<AppVolume[]>("set_app_volume", { id, volume: change.volume ?? null, muted: change.muted ?? null });
export const getNetworkState = () => invoke<NetworkState>("get_network_state");
export const setRadio = (kind: "wifi" | "bluetooth", on: boolean) => invoke<NetworkState>("set_radio", { kind, on });
export function onNetworkChanged(callback: (state: NetworkState) => void): Promise<UnlistenFn> {
  return listen<NetworkState>("network-changed", (event) => callback(event.payload));
}
export const openSettings = (page: "sound" | "network" | "wifi" | "bluetooth" | "location" | "networks") => invoke<void>("open_settings", { page });
/** Einstellungsfenster (settings_window.rs). */
export interface AppSettings {
  lyrics: boolean;
  visualizer: boolean;
  replaceTaskbar: boolean;
  reserveDockSpace: boolean;
  trayIcons: boolean;
  realGlass: boolean;
  jarvis: boolean;
}
export const openSettingsWindow = () => invoke<void>("open_settings_window");
export const closeSettingsWindow = () => invoke<void>("close_settings_window");
export const getAppSettings = () => invoke<AppSettings>("get_app_settings");
export const setAppSetting = (key: keyof AppSettings, value: boolean) => invoke<void>("set_app_setting", { key, value });
/** Theme (Optik des Docks), siehe theme.ts / theme.rs. */
export const getTheme = () => invoke<Theme>("get_theme");
export const setTheme = (theme: Theme) => invoke<Theme>("set_theme", { theme });
export function onThemeChanged(callback: (theme: Theme) => void): Promise<UnlistenFn> {
  return listen<Theme>("theme-changed", (event) => callback(event.payload));
}
/** Tray-Icons (Infobereich) der Programme. */
export const trayIcons = () => invoke<TrayItem[]>("tray_icons");
export const trayClick = (id: string, button: "left" | "right" | "double") => invoke<void>("tray_click", { id, button });
export function onTrayChanged(callback: (items: TrayItem[]) => void): Promise<UnlistenFn> {
  return listen<TrayItem[]>("tray-changed", (event) => callback(event.payload));
}
/** Klicks außerhalb des Docks melden lassen (nur solange ein Panel offen ist). */
export const watchOutsideClicks = (on: boolean) => invoke<void>("watch_outside_clicks", { on });
/** Ist diese Seite das Dock des Hauptbildschirms? (weitere Bildschirme: "dock-N") */
export const isMainDock = () => getCurrentWebviewWindow().label === "main";

/** Klick neben dieses Dock. Das Ereignis geht an alle Docks (eins pro Bildschirm), mit dem
 *  Namen des Docks, auf das geklickt wurde – Klicks auf das eigene Dock zählen nicht. */
export function onOutsideClick(callback: () => void): Promise<UnlistenFn> {
  const own = getCurrentWebviewWindow().label;
  return listen<string | null>("outside-click", (event) => {
    if (event.payload !== own) callback();
  });
}

// --- Schnellsuche (Etappe 5, Teil B) ---
export const searchEntries = () => invoke<SearchEntry[]>("search_entries");
export const toggleSearch = () => invoke<void>("toggle_search");
/** Suche und Startmenü schließen. */
export const hidePopups = () => invoke<void>("hide_popups");
/** Startmenü über dem Balken öffnen/schließen; Punkt = linke obere Ecke des Balkens (CSS-Pixel). */
export const toggleStartMenu = (anchor: { x: number; y: number }) => invoke<void>("toggle_start_menu", { anchor });
export type PowerAction = "lock" | "signout" | "restart" | "shutdown";
export const powerAction = (action: PowerAction) => invoke<void>("power_action", { action });
export function onStartOpened(callback: () => void): Promise<UnlistenFn> {
  return listen("start-opened", () => callback());
}
export const openSearchResult = (path: string) => invoke<void>("open_search_result", { path });
export const searchWeb = (query: string) => invoke<void>("search_web", { query });
export function onSearchOpened(callback: () => void): Promise<UnlistenFn> {
  return listen("search-opened", () => callback());
}
/** Dieses Aufklapp-Fenster (Suche/Startmenü) wurde versteckt. `listen` hört auf jedes Ziel –
 *  darum nach dem eigenen Fensternamen filtern. */
export function onPopupHidden(callback: () => void): Promise<UnlistenFn> {
  const own = getCurrentWebviewWindow().label;
  return listen<string>("popup-hidden", (event) => {
    if (event.payload === own) callback();
  });
}

// --- WLAN-/Bluetooth-Listen im Kontrollzentrum ---
/** Fehler "location" = Windows erlaubt die WLAN-Suche nur mit Standortzugriff. */
export const wifiScan = () => invoke<WifiNetwork[]>("wifi_scan");
export const wifiConnect = (ssid: string, password?: string) => invoke<ConnectOutcome>("wifi_connect", { ssid, password: password ?? null });
export const wifiDisconnect = () => invoke<void>("wifi_disconnect");
export const bluetoothDevices = () => invoke<BtDevice[]>("bluetooth_devices");
export const bluetoothPair = (id: string) => invoke<boolean>("bluetooth_pair", { id });

// --- Timer (timer.rs) ---
export interface TimerInfo {
  durationMs: number;
  remainingMs: number;
  running: boolean;
  /** Ende als Unix-Zeit (ms), solange er läuft. */
  endsAtMs: number | null;
}
export type TimerAction = "start" | "pause" | "resume" | "reset" | "add";
export const getTimer = () => invoke<TimerInfo>("get_timer");
export const timerAction = (action: TimerAction, ms?: number) => invoke<TimerInfo>("timer_action", { action, ms: ms ?? null });
export function onTimerChanged(callback: (info: TimerInfo) => void): Promise<UnlistenFn> {
  return listen<TimerInfo>("timer-changed", (event) => callback(event.payload));
}
/** Timer abgelaufen (Länge in ms). */
export function onTimerDone(callback: (durationMs: number) => void): Promise<UnlistenFn> {
  return listen<number>("timer-done", (event) => callback(event.payload));
}

// --- Jarvis (Sprachassistent, eigenes Python-Programm, siehe src-tauri/src/jarvis.rs) ---
export interface JarvisStatus {
  /** Jarvis ist installiert (Dokumente\Jarvis) und im Dock eingeschaltet. */
  available: boolean;
  connected: boolean;
}
export type JarvisAction = "klick" | "doppelklick" | "fenster" | "stopp" | "antwort" | "senden" | "schluessel";
export const jarvisStatus = () => invoke<JarvisStatus>("jarvis_status");
/** Klick startet Jarvis, falls er nicht läuft; `yes` nur bei „antwort“. */
export const jarvisAction = (action: JarvisAction, yes: boolean | null = null, text: string | null = null) =>
  invoke<void>("jarvis_action", { action, yes, text });
export function onJarvisEvent(callback: (event: { name: string; args: unknown[] }) => void): Promise<UnlistenFn> {
  return listen<{ name: string; args: unknown[] }>("jarvis-event", (event) => callback(event.payload));
}
export function onJarvisConnected(callback: (connected: boolean) => void): Promise<UnlistenFn> {
  return listen<boolean>("jarvis-connected", (event) => callback(event.payload));
}

/** Videos bei YT Music suchen (für Musik aus anderen Apps, siehe musicVideoLookup.ts). */
export const searchMusicVideos = (query: string) =>
  invoke<import("./musicVideoLookup").RawCandidate[]>("search_music_videos", { query });
