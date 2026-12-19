//! Glas-Startmenü (Etappe 5, Teil C): eigenes Fenster (Route `/start`) über dem Start-Knopf.

use serde::Deserialize;
use tauri::{AppHandle, WebviewWindow};

use crate::popup_window::{self, Placement, Popup};

pub const START: Popup = Popup {
    label: "start",
    route: "start",
    title: "Prisma Start",
    width: 620.0,
    height: 680.0, // oben 40 px Luft fürs Überschwingen der Blase (StartMenu.svelte)
    opened_event: "start-opened",
};
/// Abstand zwischen Startmenü und Dock-Balken (CSS-Pixel).
const GAP: f64 = 10.0;

/// Punkt im Dock-Fenster (CSS-Pixel): linke obere Ecke des Balkens.
#[derive(Debug, Deserialize)]
pub struct Anchor {
    x: f64,
    y: f64,
}

#[tauri::command]
pub fn toggle_start_menu(app: AppHandle, window: WebviewWindow, anchor: Anchor) -> Result<(), String> {
    let placement = placement(&window, &anchor)?;
    popup_window::toggle(&app, &START, placement).inspect_err(|e| log::error!("{e}"))
}

/// Über dem Balken des Docks, in dem geklickt wurde (jeder Bildschirm hat eins).
fn placement(dock: &WebviewWindow, anchor: &Anchor) -> Result<Placement, String> {
    let origin = dock.inner_position().map_err(|e| format!("Dock-Position: {e}"))?;
    let scale = dock.scale_factor().unwrap_or(1.0);
    Ok(Placement::AboveAt {
        left: origin.x + (anchor.x * scale) as i32,
        bottom: origin.y + ((anchor.y - GAP) * scale) as i32,
    })
}

#[tauri::command]
pub fn hide_popups(app: AppHandle) -> Result<(), String> {
    popup_window::hide(&app, &START).inspect_err(|e| log::error!("{e}"))?;
    popup_window::hide(&app, &crate::search_window::SEARCH).inspect_err(|e| log::error!("{e}"))
}

#[tauri::command]
pub fn power_action(app: AppHandle, action: String) -> Result<(), String> {
    hide_popups(app)?;
    crate::power::run(&action).inspect_err(|e| log::error!("{e}"))
}
