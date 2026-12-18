//! Dock und Glas dürfen nie minimiert bleiben. Win+D/Win+M, „Desktop anzeigen“ oder
//! Explorer können auch Werkzeugfenster minimieren – dann verschwindet das Dock
//! (Windows schiebt es nach -32000) und kommt von selbst nicht wieder.
//! Eine Fenster-Unterklasse merkt das Minimieren (`WM_SIZE` + `SIZE_MINIMIZED`) und
//! stellt das Fenster sofort wieder her, ohne es zu aktivieren.

use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    IsIconic, IsWindowVisible, PostMessageW, ShowWindow, SIZE_MINIMIZED, SW_SHOWNOACTIVATE, WM_APP, WM_SIZE,
};

/// Eigene Nachricht: „gleich wiederherstellen“ (nicht mitten in WM_SIZE umschalten).
const MSG_RESTORE: u32 = WM_APP + 0x51;
/// Kennung der Unterklasse (1 und 2 nutzt dock_window.rs).
const SUBCLASS_ID: usize = 3;

/// Unterklasse anhängen.
///
/// SAFETY: Muss im Thread aufgerufen werden, der das Fenster erzeugt hat.
pub unsafe fn keep_restored(hwnd: HWND, name: &str) {
    unsafe extern "system" fn subclass(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM, _id: usize, _data: usize) -> LRESULT {
        if msg == WM_SIZE && wparam.0 as u32 == SIZE_MINIMIZED {
            // SAFETY: eigene Nachricht an das eigene Fenster.
            if let Err(err) = unsafe { PostMessageW(Some(hwnd), MSG_RESTORE, WPARAM(0), LPARAM(0)) } {
                log::error!("Minimiertes Prisma-Fenster: Wiederherstellen nicht geplant: {err}");
            }
        } else if msg == MSG_RESTORE {
            log::info!("Prisma-Fenster war minimiert – wiederhergestellt");
            restore_if_minimized(hwnd);
            return LRESULT(0);
        }
        // SAFETY: Weiterleitung an die normale Fensterprozedur.
        unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
    }
    // SAFETY: siehe Funktionskommentar.
    if !unsafe { SetWindowSubclass(hwnd, Some(subclass), SUBCLASS_ID, 0) }.as_bool() {
        log::warn!("{name}: Schutz gegen Minimieren nicht möglich");
    }
}

/// Minimiertes (aber nicht verstecktes) Fenster zurückholen, ohne es zu aktivieren.
pub fn restore_if_minimized(hwnd: HWND) {
    // SAFETY: Abfragen/Anzeigen eines Fensters; ungültige Handles liefern nur false.
    unsafe {
        if IsIconic(hwnd).as_bool() && IsWindowVisible(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_SHOWNOACTIVATE); // Rückgabe = war vorher sichtbar, kein Fehler
        }
    }
}
