//! Befehle, die die Oberfläche mit `invoke(...)` aufrufen darf.
//! Jeder Fehler wird geloggt UND an die Oberfläche zurückgegeben.

use serde::Serialize;
use tauri::{AppHandle, Emitter, Manager, State, WebviewWindow};

use crate::thumbnails::{self, ThumbRect, WindowPreview};
use crate::dock_window::{self, BarRect};
use crate::settings::{self, PinnedApp};
use crate::state::{lock, AppState};
use crate::window_tracker::RunningState;
use crate::{app_actions, app_info, icons, paths};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct DockState {
    pub pinned: Vec<PinnedApp>,
    pub running: RunningState,
}

fn logged<T>(result: Result<T, String>) -> Result<T, String> {
    if let Err(err) = &result {
        log::error!("{err}");
    }
    result
}

/// Fenster und "letzter Vordergrund" einer App aus dem Tracker.
fn windows_of(state: &AppState, path: &str) -> (Vec<isize>, Option<isize>) {
    let running = lock(&state.running, "Laufende Apps");
    let windows = running
        .apps
        .iter()
        .find(|app| paths::same_path(&app.path, path))
        .map(|app| app.windows.clone())
        .unwrap_or_default();
    (windows, running.last_foreground)
}

#[tauri::command]
pub fn get_dock_state(state: State<'_, AppState>) -> DockState {
    DockState {
        pinned: lock(&state.settings, "Einstellungen").pinned.clone(),
        running: lock(&state.running, "Laufende Apps").clone(),
    }
}

#[tauri::command]
pub async fn get_icon(path: String, state: State<'_, AppState>) -> Result<String, String> {
    let key = paths::normalize(&path);
    if let Some(url) = lock(&state.icons, "Icons").get(&key) {
        return Ok(url.clone());
    }
    // Kein Icon ist ein erwarteter Fall (z. B. Store-Apps) → Warnung, kein Fehler.
    let url = icons::icon_data_url(&path).inspect_err(|e| log::warn!("{e}"))?;
    lock(&state.icons, "Icons").insert(key, url.clone());
    Ok(url)
}

#[tauri::command]
pub async fn activate_app(path: String, state: State<'_, AppState>) -> Result<(), String> {
    let (windows, last_foreground) = windows_of(&state, &path);
    logged(app_actions::activate(&path, &windows, last_foreground)).map(|_| ())
}

#[tauri::command]
pub fn quit_app(path: String, state: State<'_, AppState>) -> Result<(), String> {
    let (windows, _) = windows_of(&state, &path);
    logged(app_actions::close_all(&windows))
}

#[tauri::command]
pub fn pin_app(path: String, state: State<'_, AppState>) -> Result<Vec<PinnedApp>, String> {
    let mut settings = lock(&state.settings, "Einstellungen");
    let name = app_info::display_name(&path);
    if settings.pin(PinnedApp { name, path: path.clone() }) {
        logged(settings::save(&paths::settings_file(), &settings))?;
        log::info!("Angepinnt: {path}");
    }
    Ok(settings.pinned.clone())
}

#[tauri::command]
pub fn unpin_app(path: String, state: State<'_, AppState>) -> Result<Vec<PinnedApp>, String> {
    let mut settings = lock(&state.settings, "Einstellungen");
    if settings.unpin(&path) {
        logged(settings::save(&paths::settings_file(), &settings))?;
        log::info!("Gelöst: {path}");
    }
    Ok(settings.pinned.clone())
}

#[tauri::command]
/// `glass`: nur während einer Panel-Animation – wo das Glas gerade sein soll (sonst = `panels`).
/// `neck`: Hals zwischen Panel und Balken in diesem Bild (nur während der Blasen-Animation).
#[allow(clippy::too_many_arguments)]
pub fn set_dock_layout(
    app: AppHandle,
    window: WebviewWindow,
    bar: BarRect,
    expanded: bool,
    panels: Vec<BarRect>,
    glass: Option<Vec<BarRect>>,
    neck: Option<crate::neck_glass::NeckScene>,
) -> Result<(), String> {
    logged(dock_window::update_layout(&app, &window, bar, expanded, panels, glass, neck))
}

/// Titel und Größen der Fenster für die Vorschau.
#[tauri::command]
pub fn describe_windows(windows: Vec<isize>) -> Vec<WindowPreview> {
    thumbnails::describe(&windows)
}

/// Live-Miniaturen an diese Stellen legen (leere Liste = alle weg).
#[tauri::command]
pub fn show_thumbnails(window: WebviewWindow, rects: Vec<ThumbRect>) -> Result<(), String> {
    if rects.is_empty() {
        thumbnails::hide_all();
        return Ok(());
    }
    logged(dock_window::show_thumbnails(&window, &rects))
}

/// Ein einzelnes Fenster nach vorne holen (Klick auf eine Miniatur).
#[tauri::command]
pub fn focus_window(hwnd: isize) -> Result<(), String> {
    logged(app_actions::bring_to_front(hwnd))
}

/// Ein einzelnes Fenster schließen (× in der Vorschau).
#[tauri::command]
pub fn close_window(hwnd: isize) -> Result<(), String> {
    logged(app_actions::close_all(&[hwnd]))
}

#[tauri::command]
pub fn open_start_menu() {
    app_actions::open_start_menu();
}

/// Was gerade spielt (beim Start der Oberfläche; danach kommt das Ereignis `media-changed`).
#[tauri::command]
pub fn get_media() -> Option<crate::media_info::MediaInfo> {
    crate::media::current()
}

/// Play/Pause ("toggle"), "next" oder "previous" – async, weil Windows dafür kurz wartet.
#[tauri::command]
pub async fn media_control(action: String) -> Result<(), String> {
    logged(crate::media::control(&action))
}

/// An eine Stelle im Lied spulen (ms ab Anfang).
#[tauri::command]
pub async fn media_seek(position_ms: u64) -> Result<(), String> {
    logged(crate::media::seek(position_ms))
}

/// Songtext zum aktuellen Titel (lrclib.net). `None`, wenn keiner gefunden wurde
/// oder Songtexte in den Einstellungen ausgeschaltet sind.
#[tauri::command]
pub async fn get_lyrics(
    artist: String,
    title: String,
    album: String,
    duration_ms: Option<u64>,
    video_id: Option<String>,
    state: State<'_, AppState>,
) -> Result<Option<crate::lyrics::Lyrics>, String> {
    if !lock(&state.settings, "Einstellungen").lyrics {
        return Ok(None);
    }
    // Für die Fehlersuche (Text zu früh/zu spät?): welche Quelle hat gewonnen.
    let label = format!("{artist} – {title} ({})", video_id.as_deref().unwrap_or("ohne Video-ID"));
    // Netzwerk und Warten blockieren: in einem eigenen Thread, damit andere Befehle weiterlaufen.
    let result = tauri::async_runtime::spawn_blocking(move || {
        // lrclib gleichzeitig laden, während die Erweiterung bei YT Music nachschlägt.
        let lrclib = std::thread::spawn(move || crate::lyrics::fetch(&artist, &title, &album, duration_ms));
        let youtube = video_id.and_then(|id| crate::bridge::youtube_lyrics(&id, std::time::Duration::from_secs(4)));
        if youtube.as_ref().is_some_and(|yt| yt.synced.is_some()) {
            // Genaueste Quelle schon da – lrclib läuft im Hintergrund zu Ende (füllt nur den Speicher).
            return Ok(crate::lyrics::pick(None, youtube));
        }
        let lrclib = lrclib.join().map_err(|_| "lrclib-Thread abgestürzt".to_string())??;
        Ok(crate::lyrics::pick(lrclib, youtube))
    })
    .await
    .map_err(|e| format!("Songtext-Thread: {e}"))?;
    if let Ok(found) = &result {
        match found {
            Some(lyrics) => {
                let first = lyrics.synced.as_deref().and_then(|s| s.lines().find(|l| l.starts_with('['))).unwrap_or("ohne Zeiten");
                log::info!("Songtext für {label}: {} – erste Zeile {first}", lyrics.source);
            }
            None => log::info!("Kein Songtext für {label}"),
        }
    }
    logged(result)
}

/// Warteschlange von YT Music für den Musik-Modus (leer ohne Erweiterung).
#[tauri::command]
pub fn get_queue() -> Vec<crate::queue::QueueItem> {
    crate::queue::current()
}

/// Musikvideo-Fenster zeigen/verstecken (die Video-Seite weiß, wann ein Video wirklich läuft).
#[tauri::command]
pub fn set_video_visible(app: AppHandle, visible: bool) -> Result<(), String> {
    logged(crate::wallpaper::set_visible(&app, visible))
}

/// Ereignis an alle Fenster, wenn das Musikvideo ein- oder ausgeschaltet wird (Nutzlast: bool).
pub const MUSIC_VIDEO_ENABLED_EVENT: &str = "music-video-enabled";

#[tauri::command]
pub fn get_music_video_enabled(state: State<'_, AppState>) -> bool {
    lock(&state.settings, "Einstellungen").music_video
}

/// Video-Knopf im Widget: merken (settings.json) und allen Fenstern Bescheid geben.
#[tauri::command]
pub fn set_music_video_enabled(app: AppHandle, enabled: bool, state: State<'_, AppState>) -> Result<(), String> {
    {
        let mut settings = lock(&state.settings, "Einstellungen");
        settings.music_video = enabled;
        logged(settings::save(&paths::settings_file(), &settings))?;
    }
    log::info!("Musikvideo {}", if enabled { "eingeschaltet" } else { "ausgeschaltet" });
    if !enabled {
        // Die Video-Seite spielt erst ihre Schluss-Animation und versteckt sich dann selbst.
        hide_video_later(app.clone());
    }
    app.emit(MUSIC_VIDEO_ENABLED_EVENT, enabled).map_err(|e| format!("Musikvideo-Ereignis: {e}"))
}

/// Sicherheitsnetz: Hängt die Video-Seite, ist das Fenster spätestens nach dieser Zeit weg.
const VIDEO_HIDE_FALLBACK: std::time::Duration = std::time::Duration::from_millis(2500);

fn hide_video_later(app: AppHandle) {
    let spawned = std::thread::Builder::new().name("video-hide".into()).spawn(move || {
        std::thread::sleep(VIDEO_HIDE_FALLBACK);
        // Inzwischen wieder eingeschaltet? Dann nichts tun.
        let still_off = !lock(&app.state::<AppState>().settings, "Einstellungen").music_video;
        if still_off {
            let _ = logged(crate::wallpaper::set_visible(&app, false));
        }
    });
    if let Err(err) = spawned {
        log::error!("Video-Fenster später verstecken: {err}");
    }
}

/// Ereignis an alle Fenster, wenn sich ein Songtext-Versatz ändert (Nutzlast: alle Versätze).
pub const LYRICS_OFFSETS_EVENT: &str = "lyrics-offsets";

#[tauri::command]
pub fn get_lyrics_offsets(state: State<'_, AppState>) -> std::collections::BTreeMap<String, i64> {
    lock(&state.settings, "Einstellungen").lyrics_offsets.clone()
}

/// „Text früher/später“ im Mini-Player: Versatz für ein Lied merken und allen Fenstern melden.
#[tauri::command]
pub fn set_lyrics_offset(app: AppHandle, key: String, offset_ms: i64, state: State<'_, AppState>) -> Result<i64, String> {
    let (stored, all) = {
        let mut settings = lock(&state.settings, "Einstellungen");
        let stored = crate::lyrics_offset::set(&mut settings.lyrics_offsets, &key, offset_ms);
        logged(settings::save(&paths::settings_file(), &settings))?;
        (stored, settings.lyrics_offsets.clone())
    };
    log::info!("Songtext-Versatz für {key}: {stored} ms");
    app.emit(LYRICS_OFFSETS_EVENT, all).map_err(|e| format!("Versatz-Ereignis: {e}"))?;
    Ok(stored)
}

/// Ereignis an alle Fenster, wenn der Songtext ein- oder ausgeblendet wird (Nutzlast: bool).
pub const LYRICS_VISIBLE_EVENT: &str = "lyrics-visible";

#[tauri::command]
pub fn get_lyrics_visible(state: State<'_, AppState>) -> bool {
    lock(&state.settings, "Einstellungen").show_lyrics
}

/// Songtext-Knopf im Mini-Player: merken (settings.json) und allen Fenstern Bescheid geben.
#[tauri::command]
pub fn set_lyrics_visible(app: AppHandle, visible: bool, state: State<'_, AppState>) -> Result<(), String> {
    {
        let mut settings = lock(&state.settings, "Einstellungen");
        settings.show_lyrics = visible;
        logged(settings::save(&paths::settings_file(), &settings))?;
    }
    log::info!("Songtext {}", if visible { "eingeblendet" } else { "ausgeblendet" });
    app.emit(LYRICS_VISIBLE_EVENT, visible).map_err(|e| format!("Songtext-Ereignis: {e}"))
}
