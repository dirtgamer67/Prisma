//! Aufklapp-Fenster (Schnellsuche, Startmenü): eigene Fenster, weil das Dock nie den
//! Tastatur-Fokus nimmt (WS_EX_NOACTIVATE) – hier muss man aber tippen können.
//! Schließen: Esc, Klick daneben (Fokus weg), zweiter Klick auf den Knopf im Dock.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder};

pub struct Popup {
    pub label: &'static str,
    pub route: &'static str,
    pub title: &'static str,
    pub width: f64,
    pub height: f64,
    /// Die Oberfläche setzt sich beim Öffnen zurück (Feld leeren, Listen neu laden).
    pub opened_event: &'static str,
}

/// Wohin das Fenster beim Öffnen kommt.
pub enum Placement {
    /// Waagerecht mittig, im oberen Drittel des Bildschirms mit dem Mauszeiger.
    Center,
    /// Linke untere Ecke an diesem Bildschirmpunkt (physische Pixel).
    AboveAt { left: i32, bottom: i32 },
}

/// Klick auf den Knopf im Dock, während das Fenster offen ist: Es verliert zuerst den
/// Fokus und schließt sich – kurz danach kommt der Klick an. Der soll nicht wieder öffnen.
const REOPEN_GUARD: Duration = Duration::from_millis(400);
static LAST_HIDE: Mutex<Vec<(&'static str, Instant)>> = Mutex::new(Vec::new());

pub fn create(app: &AppHandle, popup: &Popup) -> Result<(), String> {
    WebviewWindowBuilder::new(app, popup.label, WebviewUrl::App(popup.route.into()))
        .title(popup.title)
        .inner_size(popup.width, popup.height)
        .decorations(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .resizable(false)
        .shadow(false)
        .transparent(true)
        .visible(false)
        .additional_browser_args(crate::wallpaper::BROWSER_ARGS)
        .build()
        .map(|window| {
            if let Err(err) = crate::window_glass::create_for_popup(app, popup.label) {
                log::error!("{err}");
            }
            crate::webview_memory::set_saving(&window, true); // unsichtbar, bis es aufgeht
        })
        .map_err(|e| format!("{}: {e}", popup.title))
}

fn window(app: &AppHandle, popup: &Popup) -> Result<WebviewWindow, String> {
    app.get_webview_window(popup.label).ok_or_else(|| format!("{} fehlt", popup.title))
}

pub fn toggle(app: &AppHandle, popup: &Popup, placement: Placement) -> Result<(), String> {
    let window = window(app, popup)?;
    if window.is_visible().unwrap_or(false) {
        return hide(app, popup);
    }
    if just_hidden(popup.label) {
        return Ok(()); // zweiter Klick auf den Knopf = zu lassen
    }
    // Zweimal: Landet das Fenster auf einem Bildschirm mit anderer Skalierung, ändert Windows
    // seine Größe – die Position muss dann mit der neuen Skalierung nachgerechnet werden.
    for _ in 0..2 {
        let scale = window.scale_factor().unwrap_or(1.0);
        if let Some(position) = position_for(app, &window, popup, &placement, scale) {
            window.set_position(position).map_err(|e| format!("{} setzen: {e}", popup.title))?;
        }
        if window.scale_factor().unwrap_or(1.0) == scale {
            break;
        }
    }
    crate::webview_memory::set_saving(&window, false);
    window.show().map_err(|e| format!("{} zeigen: {e}", popup.title))?;
    crate::window_glass::place(app, &window); // Glas genau hinter das Panel
    window.set_focus().map_err(|e| format!("{} Fokus: {e}", popup.title))?;
    app.emit_to(popup.label, popup.opened_event, ()).map_err(|e| format!("{} geöffnet melden: {e}", popup.title))
}

fn position_for(app: &AppHandle, window: &WebviewWindow, popup: &Popup, placement: &Placement, scale: f64) -> Option<PhysicalPosition<i32>> {
    match *placement {
        Placement::Center => {
            let cursor = app.cursor_position().ok();
            let monitor = cursor
                .and_then(|p| window.monitor_from_point(p.x, p.y).ok().flatten())
                .or_else(|| window.primary_monitor().ok().flatten())?;
            let (size, pos) = (monitor.size(), monitor.position());
            Some(PhysicalPosition::new(
                pos.x + ((size.width as f64 - popup.width * scale) / 2.0) as i32,
                pos.y + (size.height as f64 * 0.22) as i32,
            ))
        }
        Placement::AboveAt { left, bottom } => Some(PhysicalPosition::new(left, bottom - (popup.height * scale) as i32)),
    }
}

fn just_hidden(label: &str) -> bool {
    LAST_HIDE
        .lock()
        .ok()
        .is_some_and(|list| list.iter().any(|(l, at)| *l == label && at.elapsed() < REOPEN_GUARD))
}

pub fn hide(app: &AppHandle, popup: &Popup) -> Result<(), String> {
    let window = window(app, popup)?;
    crate::window_glass::hide(app, popup.label); // auch wenn das Popup schon zu ist (Nachzügler)
    if !window.is_visible().unwrap_or(false) {
        return Ok(());
    }
    if let Ok(mut list) = LAST_HIDE.lock() {
        list.retain(|(l, _)| *l != popup.label);
        list.push((popup.label, Instant::now()));
    }
    window.hide().map_err(|e| format!("{} verstecken: {e}", popup.title))?;
    crate::webview_memory::set_saving(&window, true);
    // Die Seite stellt sich auf „zu“ zurück (glassShape.ts) – beim nächsten Zeigen wäre sonst kurz
    // ihr letztes Bild (das volle Panel) zu sehen, bevor die Blase startet.
    app.emit_to(popup.label, "popup-hidden", popup.label).map_err(|e| format!("{} versteckt melden: {e}", popup.title))
}
