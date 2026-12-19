//! Glas für Prismas Fenster mit Inhalt.
//! - Suche und Startmenü: ein eigenes Glas-Fenster ohne Inhalt ("search-glass", "start-glass")
//!   liegt genau hinter dem Panel; seine Fensterregion ist das Panel mit runden Ecken – wie
//!   panel_glass.rs. (Acrylic direkt am WebView-Fenster malt Windows wie einen Rahmen mit
//!   Titelleiste und hält sich nicht an eine Fensterform.)
//! - Einstellungen: Acrylic direkt am Fenster (normales Fenster mit Windows-Ecken und Schatten).
//!
//! Die Tönung macht in allen Fällen das CSS (`--window-bg`).

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{LazyLock, Mutex};

use tauri::{AppHandle, Manager, State, WebviewWindow};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{CreateRoundRectRgn, SetWindowRgn};
use windows::Win32::UI::WindowsAndMessaging::{SetWindowPos, ShowWindow, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE};

use crate::dock_window::BarRect;
use crate::state::AppState;
use crate::theme::Theme;

/// Fenster mit eigenem Glas dahinter.
const POPUPS: [&str; 2] = ["search", "start"];
const SETTINGS: &str = "settings";
/// Panel in physischen Fenster-Pixeln: links, oben, rechts, unten, Eckendurchmesser.
type Shape = (i32, i32, i32, i32, i32);
/// Zuletzt gemeldetes Panel pro Fenster.
static SHAPES: LazyLock<Mutex<HashMap<String, Shape>>> = LazyLock::new(Default::default);
/// Theme-Schalter „Fenster“ (und Unschärfe > 0, Transparenz nicht reduziert).
static ENABLED: AtomicBool = AtomicBool::new(true);

/// "search" → "search-glass"
pub fn glass_label(popup: &str) -> String {
    format!("{popup}-glass")
}

/// Alle Glas-Fenster der Popups (für Theme-Änderungen in glass_theme.rs).
pub fn glass_labels() -> impl Iterator<Item = String> {
    POPUPS.iter().map(|popup| glass_label(popup))
}

/// Glas-Fenster für ein Popup anlegen (unsichtbar, klickdurchlässig, Acrylic nach Theme).
pub fn create_for_popup(app: &AppHandle, popup: &str) -> Result<(), String> {
    ENABLED.store(current_theme(app).window_glass(), Ordering::Relaxed);
    crate::dock_glass::create(app, &glass_label(popup))
}

/// Einstellungsfenster: Acrylic direkt am Fenster.
pub fn prepare_settings(app: &AppHandle, window: &WebviewWindow) {
    apply_acrylic(window, &current_theme(app));
}

/// Theme geändert: Einstellungsfenster neu, Popup-Glas an/aus.
pub fn apply(app: &AppHandle, theme: &Theme) {
    ENABLED.store(theme.window_glass(), Ordering::Relaxed);
    if let Some(window) = app.get_webview_window(SETTINGS) {
        apply_acrylic(&window, theme);
    }
    for popup in POPUPS {
        if let Some(window) = app.get_webview_window(popup)
            && window.is_visible().unwrap_or(false)
        {
            place(app, &window);
        }
    }
}

fn current_theme(app: &AppHandle) -> Theme {
    crate::state::lock(&app.state::<AppState>().settings, "Einstellungen").theme.clone()
}

fn apply_acrylic(window: &WebviewWindow, theme: &Theme) {
    let result = if theme.window_glass() {
        window_vibrancy::apply_acrylic(window, Some(theme.acrylic_rgba()))
    } else {
        window_vibrancy::clear_acrylic(window)
    };
    if let Err(err) = result {
        log::warn!("Fenster-Glas ({}): {err}", window.label());
    }
}

/// Die Seite meldet ihr Panel (CSS-Pixel); ist das Fenster offen, folgt das Glas sofort.
#[tauri::command]
pub fn set_glass_shape(app: AppHandle, window: WebviewWindow, rect: BarRect, state: State<'_, AppState>) -> Result<(), String> {
    let radius = crate::state::lock(&state.settings, "Einstellungen").theme.corners.panel_radius();
    let scale = window.scale_factor().map_err(|e| format!("Skalierung: {e}"))?;
    let px = |v: f64| (v * scale).round() as i32;
    let shape = (px(rect.x), px(rect.y), px(rect.x + rect.width), px(rect.y + rect.height), px(radius * 2.0));
    if shape.2 <= shape.0 || shape.3 <= shape.1 {
        return Ok(()); // Seite noch ohne Größe (Fenster versteckt)
    }
    let changed = SHAPES.lock().map(|mut map| map.insert(window.label().to_string(), shape) != Some(shape)).unwrap_or(true);
    if changed && window.is_visible().unwrap_or(false) {
        place(&app, &window);
    }
    Ok(())
}

/// Nach dem Zeigen eines Popups (und wenn sich sein Panel ändert): Glas genau dahinter legen.
pub fn place(app: &AppHandle, window: &WebviewWindow) {
    if let Err(err) = try_place(app, window) {
        log::warn!("Fenster-Glas ({}): {err}", window.label());
    }
}

fn try_place(app: &AppHandle, window: &WebviewWindow) -> Result<(), String> {
    let label = glass_label(window.label());
    let glass = app.get_window(&label).ok_or_else(|| format!("{label} fehlt"))?;
    let shape = SHAPES.lock().ok().and_then(|map| map.get(window.label()).copied());
    let Some((l, t, r, b, d)) = shape.filter(|_| ENABLED.load(Ordering::Relaxed)) else {
        hide_window(&glass);
        return Ok(());
    };
    let pos = window.outer_position().map_err(|e| format!("Position: {e}"))?;
    let size = window.outer_size().map_err(|e| format!("Größe: {e}"))?;
    let popup_hwnd = HWND(window.hwnd().map_err(|e| format!("Handle: {e}"))?.0); // Tauri nutzt eine ältere windows-Crate
    let glass_hwnd = HWND(glass.hwnd().map_err(|e| format!("Glas-Handle: {e}"))?.0);
    // SAFETY: eigene Fenster; die Region gehört danach Windows. +1: rechts/unten exklusiv.
    unsafe {
        if SetWindowRgn(glass_hwnd, Some(CreateRoundRectRgn(l, t, r + 1, b + 1, d.max(1), d.max(1))), true) == 0 {
            return Err("SetWindowRgn fehlgeschlagen".into());
        }
        SetWindowPos(glass_hwnd, Some(popup_hwnd), pos.x, pos.y, size.width as i32, size.height as i32, SWP_NOACTIVATE | SWP_SHOWWINDOW)
            .map_err(|e| format!("positionieren: {e}"))?;
    }
    crate::hyperglass::set_shape(glass_hwnd, popup_hwnd, &[(l, t, r, b)], d as f32 / 2.0);
    // Acrylic erst am sichtbaren Fenster frisch setzen – sonst bleibt es beim ersten Zeigen
    // hinter dem fokussierten Popup leer.
    crate::glass_theme::apply_to(&glass, glass_hwnd, &current_theme(app));
    // Nachzügler: Die Seite meldet ihre Form auch beim Schließen noch einmal – war das Popup
    // inzwischen zu, darf sein Glas nicht allein stehen bleiben.
    if !window.is_visible().unwrap_or(false) {
        hide_window(&glass);
    }
    Ok(())
}

/// Popup versteckt: sein Glas auch – und seine Form vergessen: beim nächsten Öffnen stünde sonst
/// sofort das Glas in voller Größe da, bevor die Blase von der Seite überhaupt losgeht.
pub fn hide(app: &AppHandle, popup: &str) {
    if let Ok(mut shapes) = SHAPES.lock() {
        shapes.remove(popup);
    }
    if let Some(glass) = app.get_window(&glass_label(popup)) {
        hide_window(&glass);
    }
}

/// Direkt über Windows verstecken: Tauri hat das Glas nie selbst gezeigt (SetWindowPos oben)
/// und hält dessen `hide()` deshalb für überflüssig.
fn hide_window(glass: &tauri::Window) {
    match glass.hwnd() {
        Ok(handle) => {
            // SAFETY: eigenes Fenster; der Rückgabewert sagt nur, ob es vorher sichtbar war.
            let _ = unsafe { ShowWindow(HWND(handle.0), SW_HIDE) };
            crate::hyperglass::hide(HWND(handle.0));
        }
        Err(err) => log::warn!("Fenster-Glas {} verstecken: {err}", glass.label()),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namen_der_fenster_glaeser() {
        assert_eq!(glass_label("search"), "search-glass");
        assert_eq!(glass_labels().collect::<Vec<_>>(), ["search-glass", "start-glass"]);
    }
}
