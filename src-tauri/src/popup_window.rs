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
    /// Waagerecht mittig, im oberen Drittel des Hauptbildschirms.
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
        .map(|_| ())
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
    let scale = window.scale_factor().unwrap_or(1.0);
    let position = match placement {
        Placement::Center => window.primary_monitor().ok().flatten().map(|monitor| {
            let (size, pos) = (monitor.size(), monitor.position());
            PhysicalPosition::new(
                pos.x + ((size.width as f64 - popup.width * scale) / 2.0) as i32,
                pos.y + (size.height as f64 * 0.22) as i32,
            )
        }),
        Placement::AboveAt { left, bottom } => Some(PhysicalPosition::new(left, bottom - (popup.height * scale) as i32)),
    };
    if let Some(position) = position {
        window.set_position(position).map_err(|e| format!("{} setzen: {e}", popup.title))?;
    }
    window.show().map_err(|e| format!("{} zeigen: {e}", popup.title))?;
    window.set_focus().map_err(|e| format!("{} Fokus: {e}", popup.title))?;
    app.emit_to(popup.label, popup.opened_event, ()).map_err(|e| format!("{} geöffnet melden: {e}", popup.title))
}

fn just_hidden(label: &str) -> bool {
    LAST_HIDE
        .lock()
        .ok()
        .is_some_and(|list| list.iter().any(|(l, at)| *l == label && at.elapsed() < REOPEN_GUARD))
}

pub fn hide(app: &AppHandle, popup: &Popup) -> Result<(), String> {
    let window = window(app, popup)?;
    if !window.is_visible().unwrap_or(false) {
        return Ok(());
    }
    if let Ok(mut list) = LAST_HIDE.lock() {
        list.retain(|(l, _)| *l != popup.label);
        list.push((popup.label, Instant::now()));
    }
    window.hide().map_err(|e| format!("{} verstecken: {e}", popup.title))
}
