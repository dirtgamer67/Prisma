//! Einstellungsfenster (Route `/settings`): eigenes Fenster mit Acrylic-Glas und Reitern.
//! Wird erst beim Öffnen erzeugt und beim Schließen ganz entfernt (kostet so keinen RAM).
//! Schalter liest/ändert es über `get_app_settings`/`set_app_setting` – nur die Namen
//! aus der festen Liste unten, nichts anderes aus settings.json.

use serde::Serialize;
use tauri::{AppHandle, Manager, State, WebviewUrl, WebviewWindowBuilder};

use crate::state::{lock, AppState};

pub const SETTINGS_LABEL: &str = "settings";

/// Schalter, die das Fenster zeigt. Musik-Modus und Songtext haben eigene Befehle (mit Ereignis).
#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppSettings {
    lyrics: bool,
    visualizer: bool,
    replace_taskbar: bool,
    reserve_dock_space: bool,
    tray_icons: bool,
    real_glass: bool,
    jarvis: bool,
}

/// `async`: Ein Fenster mit WebView in einem synchronen Befehl zu erzeugen, blockiert unter
/// Windows den Haupt-Thread (die Seite lädt dann nie – weißes Fenster).
#[tauri::command]
pub async fn open_settings_window(app: AppHandle) -> Result<(), String> {
    crate::start_commands::hide_popups(app.clone())?;
    if let Some(window) = app.get_webview_window(SETTINGS_LABEL) {
        window.unminimize().ok();
        window.show().map_err(|e| format!("Einstellungen zeigen: {e}"))?;
        return window.set_focus().map_err(|e| format!("Einstellungen fokussieren: {e}"));
    }
    let window = WebviewWindowBuilder::new(&app, SETTINGS_LABEL, WebviewUrl::App("settings".into()))
        .title("Prisma – Einstellungen")
        .inner_size(760.0, 540.0)
        .center()
        .decorations(false)
        .transparent(true)
        .resizable(false)
        .shadow(true)
        .additional_browser_args(crate::wallpaper::BROWSER_ARGS)
        .build()
        .map_err(|e| format!("Einstellungsfenster: {e}"))?;
    crate::window_glass::prepare_settings(&app, &window);
    log::info!("Einstellungen geöffnet");
    Ok(())
}

#[tauri::command]
pub fn close_settings_window(app: AppHandle) -> Result<(), String> {
    match app.get_webview_window(SETTINGS_LABEL) {
        Some(window) => window.destroy().map_err(|e| format!("Einstellungen schließen: {e}")),
        None => Ok(()),
    }
}

#[tauri::command]
pub fn get_app_settings(state: State<'_, AppState>) -> AppSettings {
    let s = lock(&state.settings, "Einstellungen");
    AppSettings {
        lyrics: s.lyrics,
        visualizer: s.visualizer,
        replace_taskbar: s.replace_taskbar,
        reserve_dock_space: s.reserve_dock_space,
        tray_icons: s.tray_icons,
        real_glass: s.real_glass,
        jarvis: s.jarvis,
    }
}

/// Einen Schalter ändern. Visualizer und Songtexte wirken sofort, der Rest nach einem Neustart.
#[tauri::command]
pub fn set_app_setting(app: AppHandle, key: String, value: bool, state: State<'_, AppState>) -> Result<(), String> {
    {
        let mut s = lock(&state.settings, "Einstellungen");
        let slot = match key.as_str() {
            "lyrics" => &mut s.lyrics,
            "visualizer" => &mut s.visualizer,
            "replaceTaskbar" => &mut s.replace_taskbar,
            "reserveDockSpace" => &mut s.reserve_dock_space,
            "trayIcons" => &mut s.tray_icons,
            "realGlass" => &mut s.real_glass,
            "jarvis" => &mut s.jarvis,
            other => return Err(format!("Unbekannte Einstellung: {other}")),
        };
        *slot = value;
        crate::settings::save(&crate::paths::settings_file(), &s).inspect_err(|e| log::error!("{e}"))?;
    }
    log::info!("Einstellung {key} = {value}");
    if key == "visualizer" {
        crate::audio_capture::set_dock_enabled(&app, value);
    }
    Ok(())
}
