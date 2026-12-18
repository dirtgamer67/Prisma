//! Das Dock meldet sich bei Windows als "AppBar" an – wie die echte Taskleiste.
//!
//! Vorteile:
//! - Windows hält unten den Platz frei: maximierte Fenster enden über dem Dock.
//! - Windows sagt uns Bescheid, wenn eine Vollbild-App (Spiel, Video) startet
//!   → Spielmodus: Dock verstecken. Das ENDE meldet Windows nicht zuverlässig,
//!   deshalb prüft `fullscreen.rs` zusätzlich selbst nach.
//!
//! Angemeldet wird das Dock-Fenster (es bewegt sich nie, nur seine Region ändert sich).
//! Platz wird nur reserviert, wenn "reserveDockSpace" an ist.

use std::sync::{Mutex, OnceLock};
use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};

use tauri::{AppHandle, Emitter};

/// Ereignis an die Oberfläche: Hover-Zustand zurücksetzen.
pub const DOCK_RESET_EVENT: &str = "dock-reset";
/// Spielmodus an/aus (Nutzlast: bool) – das Musikvideo pausiert dann.
pub const GAME_MODE_EVENT: &str = "game-mode";

use windows::Win32::Foundation::{HWND, LPARAM, RECT, WPARAM};
use windows::Win32::UI::Shell::{SHAppBarMessage, ABE_BOTTOM, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS, ABN_FULLSCREENAPP, ABN_POSCHANGED, APPBARDATA};
use windows::Win32::UI::WindowsAndMessaging::RegisterWindowMessageW;
use windows::core::w;

use crate::{taskbar, win32};

/// Fenster, über das die AppBar angemeldet ist (0 = keins).
static APPBAR_HWND: AtomicIsize = AtomicIsize::new(0);
/// Nachrichtennummer, unter der Windows uns AppBar-Neuigkeiten schickt.
static CALLBACK_MSG: AtomicU32 = AtomicU32::new(0);
/// Läuft auf dem Hauptbildschirm gerade eine Vollbild-App? (Musikvideo, Visualizer)
static FULLSCREEN: AtomicBool = AtomicBool::new(false);
/// Bildschirme (HMONITOR) mit Vollbild-App – deren Docks sind versteckt.
static HIDDEN_MONITORS: Mutex<Vec<isize>> = Mutex::new(Vec::new());
/// Zugriff auf die Tauri-Fenster, um sie im Spielmodus zu verstecken.
static APP: OnceLock<AppHandle> = OnceLock::new();

/// Ist das Dock auf diesem Bildschirm wegen einer Vollbild-App versteckt?
pub fn is_monitor_hidden(monitor: isize) -> bool {
    HIDDEN_MONITORS.lock().map(|list| list.contains(&monitor)).unwrap_or(false)
}

/// Meldet `hwnd` als AppBar am unteren Rand an und reserviert `height_px` Pixel.
pub fn register(app: &AppHandle, hwnd: HWND, height_px: i32) -> Result<(), String> {
    // SAFETY: registriert nur einen Nachrichtennamen.
    let msg = unsafe { RegisterWindowMessageW(w!("PrismaAppBarMessage")) };
    if msg == 0 {
        return Err("AppBar-Nachricht nicht registrierbar".into());
    }
    CALLBACK_MSG.store(msg, Ordering::SeqCst);
    let _ = APP.set(app.clone());

    let mut data = appbar_data(hwnd);
    data.uCallbackMessage = msg;
    // SAFETY: `data` ist vollständig ausgefüllt.
    if unsafe { SHAppBarMessage(ABM_NEW, &mut data) } == 0 {
        return Err("Windows hat die AppBar abgelehnt".into());
    }
    APPBAR_HWND.store(win32::to_raw(hwnd), Ordering::SeqCst);
    log::info!("Dock als AppBar angemeldet (reserviert: {height_px} px)");
    if height_px > 0 { reserve(height_px) } else { Ok(()) }
}

/// Reserviert unten `height_px` Pixel auf dem Hauptbildschirm.
pub fn reserve(height_px: i32) -> Result<(), String> {
    let Some(hwnd) = current() else { return Ok(()) };
    let (monitor, _) = taskbar::primary_monitor()?;
    let mut data = appbar_data(hwnd);
    data.uEdge = ABE_BOTTOM;
    data.rc = RECT { top: monitor.bottom - height_px, ..monitor };
    // SAFETY: `data` ist vollständig ausgefüllt. Windows darf das Rechteck anpassen.
    unsafe {
        SHAppBarMessage(ABM_QUERYPOS, &mut data);
        data.rc.top = data.rc.bottom - height_px; // Höhe beibehalten
        SHAppBarMessage(ABM_SETPOS, &mut data);
    }
    Ok(())
}

/// Meldet die AppBar wieder ab (beim Beenden).
pub fn remove() {
    let raw = APPBAR_HWND.swap(0, Ordering::SeqCst);
    if raw == 0 {
        return;
    }
    let mut data = appbar_data(win32::from_raw(raw));
    // SAFETY: `data` ist vollständig ausgefüllt.
    unsafe { SHAppBarMessage(ABM_REMOVE, &mut data) };
    log::info!("AppBar abgemeldet");
}

/// Aus der Fensterprozedur gerufen. Gibt `true` zurück, wenn die Nachricht uns galt.
pub fn handle_message(msg: u32, wparam: WPARAM, _lparam: LPARAM) -> bool {
    let expected = CALLBACK_MSG.load(Ordering::SeqCst);
    if expected == 0 || msg != expected {
        return false;
    }
    match wparam.0 as u32 {
        ABN_POSCHANGED => {
            // Etwas anderes hat sich verschoben (z. B. Explorer neu gestartet) → Platz erneut sichern.
            if let Err(err) = taskbar::apply() {
                log::error!("Taskleiste/Arbeitsbereich nachziehen: {err}");
            }
        }
        // Nur ein Anstoß: Die eigene Prüfung entscheidet (sonst widersprechen sich zwei Quellen).
        ABN_FULLSCREENAPP => crate::window_tracker::request_fullscreen_check(),
        _ => {}
    }
    true
}

/// Spielmodus pro Bildschirm: Docks auf `monitors` (sortiert) verstecken, die anderen zeigen.
pub fn set_fullscreen_monitors(monitors: Vec<isize>) {
    let previous = match HIDDEN_MONITORS.lock() {
        Ok(mut list) if *list != monitors => std::mem::replace(&mut *list, monitors.clone()),
        _ => return, // unverändert (oder Sperre kaputt)
    };
    if monitors.iter().any(|m| !previous.contains(m)) {
        crate::thumbnails::hide_all();
    }
    log::info!("Spielmodus: Vollbild-App auf {} Bildschirm(en)", monitors.len());
    let Some(app) = APP.get() else { return };
    // Über Tauri verstecken/zeigen – an Tauri vorbei (ShowWindow) merkt es sich den
    // Zustand nicht und lässt die Fenster danach nicht wieder erscheinen.
    for label in crate::docks::labels() {
        if let Err(err) = crate::dock_window::set_visible(app, &label, !crate::docks::is_hidden(&label)) {
            log::error!("Spielmodus ({label}): {err}");
        }
    }
    // Oberfläche soll Hover/Vergrößerung zurücksetzen (die Maus ist inzwischen woanders).
    if let Err(err) = app.emit(DOCK_RESET_EVENT, ()) {
        log::warn!("Dock-Zurücksetzen nicht gesendet: {err}");
    }
    // Musikvideo und Mithören hängen nur am Hauptbildschirm.
    let primary = crate::monitors::all().first().map(|m| m.handle);
    let active = primary.is_some_and(|p| monitors.contains(&p));
    if FULLSCREEN.swap(active, Ordering::SeqCst) != active {
        crate::audio_capture::set_game_mode(app, active);
        if let Err(err) = app.emit(GAME_MODE_EVENT, active) {
            log::warn!("Spielmodus-Ereignis nicht gesendet: {err}");
        }
    }
}

pub fn is_registered() -> bool {
    current().is_some()
}

fn current() -> Option<HWND> {
    let raw = APPBAR_HWND.load(Ordering::SeqCst);
    (raw != 0).then(|| win32::from_raw(raw))
}

fn appbar_data(hwnd: HWND) -> APPBARDATA {
    APPBARDATA { cbSize: std::mem::size_of::<APPBARDATA>() as u32, hWnd: hwnd, ..Default::default() }
}

