//! Fenster der Schnellsuche (Route `/search`). Eigenes Fenster, weil das Dock nie den
//! Tastatur-Fokus nimmt (WS_EX_NOACTIVATE) – ins Suchfeld muss man aber tippen können.
//! Öffnen: Lupe im Dock oder Alt+Leertaste (RegisterHotKey, nur solange Prisma läuft).
//! Schließen: Esc, Klick daneben (Fokus weg) oder nach dem Öffnen eines Ergebnisses.

use std::sync::Mutex;
use std::time::{Duration, Instant};

use tauri::{AppHandle, Emitter, Manager, PhysicalPosition, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, MOD_ALT, MOD_NOREPEAT, VK_SPACE};
use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

pub const SEARCH_LABEL: &str = "search";
/// Die Oberfläche leert beim Öffnen das Feld und lädt die Liste neu.
pub const SEARCH_OPENED_EVENT: &str = "search-opened";
const WIDTH: f64 = 680.0;
const HEIGHT: f64 = 560.0;
const HOTKEY_ID: i32 = 7;
/// Klick auf die Lupe, während die Suche offen ist: Das Suchfenster verliert zuerst den
/// Fokus und schließt sich – kurz danach kommt der Klick an. Der soll sie nicht wieder öffnen.
const REOPEN_GUARD: Duration = Duration::from_millis(400);
static LAST_HIDE: Mutex<Option<Instant>> = Mutex::new(None);

pub fn create(app: &AppHandle) -> Result<(), String> {
    WebviewWindowBuilder::new(app, SEARCH_LABEL, WebviewUrl::App("search".into()))
        .title("Prisma Suche")
        .inner_size(WIDTH, HEIGHT)
        .decorations(false)
        .skip_taskbar(true)
        .always_on_top(true)
        .resizable(false)
        .shadow(false)
        .transparent(true)
        .visible(false)
        .additional_browser_args(crate::wallpaper::BROWSER_ARGS)
        .build()
        .map_err(|e| format!("Suchfenster: {e}"))?;
    start_hotkey(app.clone());
    Ok(())
}

fn window(app: &AppHandle) -> Result<WebviewWindow, String> {
    app.get_webview_window(SEARCH_LABEL).ok_or_else(|| "Suchfenster fehlt".to_string())
}

pub fn toggle(app: &AppHandle) -> Result<(), String> {
    let window = window(app)?;
    if window.is_visible().unwrap_or(false) {
        return hide(app);
    }
    if just_hidden() {
        return Ok(()); // zweiter Klick auf die Lupe = zu lassen
    }
    // Waagerecht mittig, im oberen Drittel des Hauptbildschirms.
    if let Ok(Some(monitor)) = window.primary_monitor() {
        let (size, pos, scale) = (monitor.size(), monitor.position(), monitor.scale_factor());
        let x = pos.x + ((size.width as f64 - WIDTH * scale) / 2.0) as i32;
        let y = pos.y + (size.height as f64 * 0.22) as i32;
        window.set_position(PhysicalPosition::new(x, y)).map_err(|e| format!("Suchfenster setzen: {e}"))?;
    }
    window.show().map_err(|e| format!("Suchfenster zeigen: {e}"))?;
    window.set_focus().map_err(|e| format!("Suchfenster Fokus: {e}"))?;
    window.emit(SEARCH_OPENED_EVENT, ()).map_err(|e| format!("Suche geöffnet melden: {e}"))
}

fn just_hidden() -> bool {
    LAST_HIDE.lock().ok().and_then(|last| *last).is_some_and(|at| at.elapsed() < REOPEN_GUARD)
}

pub fn hide(app: &AppHandle) -> Result<(), String> {
    let window = window(app)?;
    if !window.is_visible().unwrap_or(false) {
        return Ok(());
    }
    if let Ok(mut last) = LAST_HIDE.lock() {
        *last = Some(Instant::now());
    }
    window.hide().map_err(|e| format!("Suchfenster verstecken: {e}"))
}

/// Alt+Leertaste in eigenem Thread mit Nachrichtenschleife (kein Polling).
fn start_hotkey(app: AppHandle) {
    let spawned = std::thread::Builder::new().name("search-hotkey".into()).spawn(move || {
        // SAFETY: Thread-Hotkey ohne Fenster; WM_HOTKEY kommt in die Schleife dieses Threads.
        if let Err(err) = unsafe { RegisterHotKey(None, HOTKEY_ID, MOD_ALT | MOD_NOREPEAT, u32::from(VK_SPACE.0)) } {
            log::warn!("Alt+Leertaste für die Suche ist schon belegt: {err}");
            return;
        }
        let mut msg = MSG::default();
        // SAFETY: normale Nachrichtenschleife dieses Threads.
        while unsafe { GetMessageW(&mut msg, None, 0, 0) }.as_bool() {
            if msg.message == WM_HOTKEY
                && msg.wParam.0 == HOTKEY_ID as usize
                && let Err(err) = toggle(&app)
            {
                log::error!("{err}");
            }
        }
    });
    if let Err(err) = spawned {
        log::error!("Such-Tastenkürzel: {err}");
    }
}
