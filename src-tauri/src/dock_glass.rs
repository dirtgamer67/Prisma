//! Glas-Fenster hinter einem Dock-Balken (ohne Inhalt, mit Acrylic) und Stil-Helfer,
//! die Dock und Glas teilen.

use tauri::{AppHandle, Manager};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, PostMessageW, SetWindowLongPtrW, GWL_EXSTYLE, WM_NCACTIVATE, WS_EX_APPWINDOW, WS_EX_NOACTIVATE,
    WS_EX_TOOLWINDOW,
};

use crate::win32;

/// Glas-Fenster `label` anlegen (unsichtbar; `update_layout` legt es unter den Balken).
pub fn create(app: &AppHandle, label: &str) -> Result<(), String> {
    let glass = tauri::window::WindowBuilder::new(app, label)
        .title("Prisma Glas")
        .decorations(false)
        // Selbst gezeichnetes Glas (hyperglass) braucht eine Umleitungs-Bitmap – die haben
        // durchsichtige Tauri-Fenster nicht (WS_EX_NOREDIRECTIONBITMAP, nur beim Anlegen wählbar).
        .transparent(!crate::hyperglass::handles(label))
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .shadow(false)
        .focused(false)
        .visible(false)
        .build()
        .map_err(|e| format!("Glas-Fenster: {e}"))?;
    let hwnd = HWND(glass.hwnd().map_err(|e| format!("Glas-Handle: {e}"))?.0); // Tauri nutzt eine ältere windows-Crate
    make_tool_window(hwnd, true);
    // Klicks gehen durch das Glas hindurch (das Dock-Fenster liegt ja davor).
    glass.set_ignore_cursor_events(true).map_err(|e| format!("Glas klickdurchlässig: {e}"))?;

    let theme = crate::state::lock(&app.state::<crate::state::AppState>().settings, "Einstellungen").theme.clone();
    crate::glass_theme::apply_to(&glass, hwnd, &theme);
    let raw = win32::to_raw(hwnd);
    on_main_thread(app, move || {
        let hwnd = win32::from_raw(raw);
        // SAFETY: läuft im Haupt-Thread, der alle Tauri-Fenster erzeugt.
        unsafe {
            keep_active_look(hwnd);
            crate::stay_visible::keep_restored(hwnd, "Glas");
        }
    });
    Ok(())
}

/// Unterklassen (SetWindowSubclass) dürfen nur im Thread des Fensters gesetzt werden –
/// alle Tauri-Fenster gehören dem Haupt-Thread. Docks für neue Bildschirme entstehen aber
/// im Bildschirm-Wächter-Thread.
pub fn on_main_thread(app: &AppHandle, task: impl FnOnce() + Send + 'static) {
    if let Err(err) = app.run_on_main_thread(task) {
        log::error!("Aufgabe für den Haupt-Thread: {err}");
    }
}

/// Nicht in der Taskleiste und nicht in Alt+Tab: Werkzeugfenster-Stil.
pub fn make_tool_window(hwnd: HWND, no_activate: bool) {
    // SAFETY: ändert nur Stil-Bits unseres eigenen, noch unsichtbaren Fensters.
    unsafe {
        let mut style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        style = (style | WS_EX_TOOLWINDOW.0) & !WS_EX_APPWINDOW.0;
        if no_activate {
            style |= WS_EX_NOACTIVATE.0;
        }
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style as isize);
    }
}

/// Windows 11 schaltet Acrylic bei inaktiven Fenstern ab. Das Glas-Fenster
/// behauptet deshalb immer "ich bin aktiv", damit das Glas sichtbar bleibt.
///
/// SAFETY: Muss im Thread aufgerufen werden, der das Fenster erzeugt hat.
unsafe fn keep_active_look(hwnd: HWND) {
    unsafe extern "system" fn subclass(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM, _id: usize, _data: usize) -> LRESULT {
        // SAFETY: Weiterleitung an die normale Fensterprozedur.
        unsafe {
            if msg == WM_NCACTIVATE {
                return DefSubclassProc(hwnd, msg, WPARAM(1), lparam);
            }
            DefSubclassProc(hwnd, msg, wparam, lparam)
        }
    }
    // SAFETY: siehe Funktionskommentar.
    unsafe {
        if !SetWindowSubclass(hwnd, Some(subclass), 1, 0).as_bool() {
            log::warn!("Glas-Fenster: Aktiv-Trick nicht möglich");
            return;
        }
        if let Err(err) = PostMessageW(Some(hwnd), WM_NCACTIVATE, WPARAM(1), LPARAM(0)) {
            log::warn!("Glas-Fenster aktivieren: {err}");
        }
    }
}
