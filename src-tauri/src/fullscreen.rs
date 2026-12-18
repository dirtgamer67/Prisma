//! Spielmodus: Erkennt, ob eine App den Hauptbildschirm komplett bedeckt.
//!
//! Entschieden wird IMMER hier, im Tracker-Thread – nie direkt durch Windows.
//! Geprüft wird:
//! - wenn Windows über die AppBar "Vollbild" meldet (nur ein Anstoß, siehe appbar.rs),
//! - bei jedem Vordergrund-Wechsel (vom Fenster-Tracker gerufen) und
//! - solange eine Vollbild-App läuft, wenn ihr Fenster sich ändert: Größe (z. B.
//!   Video im Browser verlässt das Vollbild mit Esc), versteckt oder geschlossen.
//!   Dieser Zusatz-Hook lauscht nur auf das eine Programm und nur im Spielmodus.

use std::cell::Cell;

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{MonitorFromPoint, MonitorFromWindow, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY};
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::WindowsAndMessaging::{
    GetAncestor, GetForegroundWindow, GetWindowRect, IsZoomed, WindowFromPoint, GA_ROOT, GetWindowThreadProcessId, IsWindowVisible, CHILDID_SELF, EVENT_OBJECT_DESTROY,
    EVENT_OBJECT_LOCATIONCHANGE, OBJID_WINDOW, WINEVENT_OUTOFCONTEXT,
};

use crate::{appbar, taskbar, win32};

thread_local! {
    /// Aktiver Zusatz-Hook und das Fenster, das wir beobachten.
    static WATCH: Cell<Option<(HWINEVENTHOOK, isize)>> = const { Cell::new(None) };
}

/// Prüft das aktuelle Vordergrundfenster (Tracker-Thread).
pub fn check_now(own_pid: u32) {
    // SAFETY: liest nur, welches Fenster vorne ist.
    on_foreground(unsafe { GetForegroundWindow() }, own_pid);
}

/// Vom Fenster-Tracker bei jedem Vordergrund-Wechsel gerufen (Tracker-Thread).
/// Kandidaten: das Vordergrundfenster und – für "immer oben"-Fenster ohne Fokus –
/// das Fenster in der Bildschirmmitte.
pub fn on_foreground(foreground: HWND, own_pid: u32) {
    if !appbar::is_registered() {
        return;
    }
    let found = [foreground, window_at_primary_center()].into_iter().find(|&hwnd| is_fullscreen_app(hwnd, own_pid));
    appbar::set_fullscreen(found.is_some());
    watch(found);
}

fn is_fullscreen_app(hwnd: HWND, own_pid: u32) -> bool {
    if hwnd.0.is_null() {
        return false;
    }
    let info = win32::window_info(hwnd);
    // Eigene Fenster, Desktop und Taskleiste sind nie eine Vollbild-App.
    let ignored = info.pid == own_pid || matches!(info.class_name.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd");
    !ignored && covers_primary_monitor(hwnd)
}

/// Oberstes Hauptfenster in der Mitte des Hauptbildschirms.
fn window_at_primary_center() -> HWND {
    let Ok((m, _)) = taskbar::primary_monitor() else { return HWND::default() };
    let center = POINT { x: (m.left + m.right) / 2, y: (m.top + m.bottom) / 2 };
    // SAFETY: liest nur, welches Fenster an einem Punkt liegt.
    unsafe { GetAncestor(WindowFromPoint(center), GA_ROOT) }
}

/// Beobachtet Größenänderungen von `target` (oder hört damit auf bei `None`).
fn watch(target: Option<HWND>) {
    let current = WATCH.get();
    if current.map(|(_, raw)| raw) == target.map(win32::to_raw) {
        return;
    }
    if let Some((hook, _)) = current {
        // SAFETY: Hook wurde in diesem Thread angelegt.
        unsafe {
            let _ = UnhookWinEvent(hook);
        }
        WATCH.set(None);
    }
    let Some(hwnd) = target else { return };
    let mut pid = 0;
    // SAFETY: liest nur die Prozess-ID; Hook lauscht nur auf diesen Prozess.
    let hook = unsafe {
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        // Bereich DESTROY … LOCATIONCHANGE: geschlossen, versteckt, verschoben/vergrößert.
        SetWinEventHook(EVENT_OBJECT_DESTROY, EVENT_OBJECT_LOCATIONCHANGE, None, Some(on_window_change), pid, 0, WINEVENT_OUTOFCONTEXT)
    };
    if hook.0.is_null() {
        log::warn!("Spielmodus: Größenänderungen nicht beobachtbar");
        return;
    }
    WATCH.set(Some((hook, win32::to_raw(hwnd))));
}

unsafe extern "system" fn on_window_change(_hook: HWINEVENTHOOK, _event: u32, hwnd: HWND, id_object: i32, id_child: i32, _thread: u32, _time: u32) {
    let watched = WATCH.get().map(|(_, raw)| raw);
    if id_object != OBJID_WINDOW.0 || id_child != CHILDID_SELF as i32 || watched != Some(win32::to_raw(hwnd)) {
        return;
    }
    if !covers_primary_monitor(hwnd) {
        check_now(std::process::id()); // vielleicht ist ja ein anderes Fenster im Vollbild
    }
}

fn covers_primary_monitor(hwnd: HWND) -> bool {
    let Ok((monitor, _)) = taskbar::primary_monitor() else { return false };
    let mut rect = RECT::default();
    // SAFETY: liest nur Position und Bildschirm eines Fensters.
    unsafe {
        let primary = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        IsWindowVisible(hwnd).as_bool()
            && MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST) == primary
            && GetWindowRect(hwnd, &mut rect).is_ok()
            && is_fullscreen(&rect, &monitor, IsZoomed(hwnd).as_bool())
    }
}

/// Vollbild = deckt den Bildschirm UND ist kein maximiertes Fenster. Ohne Windows-Taskleiste
/// ist der Arbeitsbereich der ganze Bildschirm – ein maximierter Explorer deckt ihn dann
/// auch ab, ist aber kein Spiel. Echte Vollbild-Spiele und -Videos sind nie „maximiert“.
fn is_fullscreen(window: &RECT, monitor: &RECT, maximized: bool) -> bool {
    !maximized && covers(window, monitor)
}

/// Bedeckt `window` den ganzen `monitor`? (Maximierte Fenster tun das nicht,
/// weil sie nur bis zum Dock reichen.)
fn covers(window: &RECT, monitor: &RECT) -> bool {
    window.left <= monitor.left && window.top <= monitor.top && window.right >= monitor.right && window.bottom >= monitor.bottom
}

#[cfg(test)]
mod tests {
    use super::*;

    const MONITOR: RECT = RECT { left: 0, top: 0, right: 3840, bottom: 2160 };

    #[test]
    fn fullscreen_window_covers_monitor() {
        assert!(covers(&MONITOR, &MONITOR));
        assert!(covers(&RECT { left: -1, top: -1, right: 3841, bottom: 2161 }, &MONITOR));
    }

    #[test]
    fn maximized_window_without_taskbar_is_no_game() {
        // Ohne Taskleiste ragt ein maximiertes Fenster über den ganzen Bildschirm hinaus.
        let maximized = RECT { left: -8, top: -8, right: 3848, bottom: 2168 };
        assert!(covers(&maximized, &MONITOR));
        assert!(!is_fullscreen(&maximized, &MONITOR, true));
        assert!(is_fullscreen(&MONITOR, &MONITOR, false));
    }

    #[test]
    fn maximized_window_does_not_cover_monitor() {
        // Maximiert: ragt seitlich 8 px raus, endet aber über dem Dock.
        assert!(!covers(&RECT { left: -8, top: -8, right: 3848, bottom: 2054 }, &MONITOR));
        assert!(!covers(&RECT { left: 100, top: 100, right: 900, bottom: 700 }, &MONITOR));
    }
}
