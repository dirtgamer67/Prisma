//! Spielmodus: Erkennt, welche Bildschirme eine App komplett bedeckt (Spiel, Video).
//! Das Dock auf so einem Bildschirm wird versteckt, die anderen bleiben.
//!
//! Entschieden wird IMMER hier, im Tracker-Thread – nie direkt durch Windows.
//! Geprüft wird:
//! - wenn Windows über die AppBar "Vollbild" meldet (nur ein Anstoß, siehe appbar.rs),
//! - bei jedem Vordergrund-Wechsel (vom Fenster-Tracker gerufen) und
//! - solange Vollbild-Apps laufen, wenn ihr Fenster sich ändert: Größe (z. B.
//!   Video im Browser verlässt das Vollbild mit Esc), versteckt oder geschlossen.
//!   Diese Zusatz-Hooks lauschen nur auf diese Programme und nur im Spielmodus.

use std::cell::RefCell;

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST};
use windows::Win32::UI::Accessibility::{SetWinEventHook, UnhookWinEvent, HWINEVENTHOOK};
use windows::Win32::UI::WindowsAndMessaging::{
    GetAncestor, GetForegroundWindow, GetWindowRect, IsZoomed, WindowFromPoint, GA_ROOT, GetWindowThreadProcessId, IsWindowVisible, CHILDID_SELF, EVENT_OBJECT_DESTROY,
    EVENT_OBJECT_LOCATIONCHANGE, OBJID_WINDOW, WINEVENT_OUTOFCONTEXT,
};

use crate::{appbar, monitors, win32};

thread_local! {
    /// Aktive Zusatz-Hooks und die Fenster, die wir beobachten.
    static WATCH: RefCell<Vec<(HWINEVENTHOOK, isize)>> = const { RefCell::new(Vec::new()) };
}

/// Prüft das aktuelle Vordergrundfenster (Tracker-Thread).
pub fn check_now(own_pid: u32) {
    // SAFETY: liest nur, welches Fenster vorne ist.
    on_foreground(unsafe { GetForegroundWindow() }, own_pid);
}

/// Vom Fenster-Tracker bei jedem Vordergrund-Wechsel gerufen (Tracker-Thread).
/// Kandidaten: das Vordergrundfenster und – für Vollbild-Videos auf einem Bildschirm, während
/// man auf einem anderen arbeitet – das oberste Fenster in der Mitte jedes Bildschirms.
pub fn on_foreground(foreground: HWND, own_pid: u32) {
    if !appbar::is_registered() {
        return;
    }
    let mut candidates = vec![foreground];
    candidates.extend(monitors::all().iter().map(|m| window_at_center(&m.rect)));
    let mut found: Vec<(isize, isize)> = Vec::new(); // (Fenster, Bildschirm)
    for hwnd in candidates {
        let raw = win32::to_raw(hwnd);
        if found.iter().all(|(w, _)| *w != raw)
            && let Some(monitor) = fullscreen_monitor(hwnd, own_pid)
        {
            found.push((raw, monitor));
        }
    }
    let mut covered: Vec<isize> = found.iter().map(|(_, m)| *m).collect();
    covered.sort_unstable();
    covered.dedup();
    appbar::set_fullscreen_monitors(covered);
    watch(found.iter().map(|(w, _)| *w).collect());
}

/// Bildschirm, den `hwnd` als Vollbild-App bedeckt.
fn fullscreen_monitor(hwnd: HWND, own_pid: u32) -> Option<isize> {
    if hwnd.0.is_null() {
        return None;
    }
    let info = win32::window_info(hwnd);
    // Eigene Fenster, Desktop und Taskleisten sind nie eine Vollbild-App.
    let ignored = info.pid == own_pid || matches!(info.class_name.as_str(), "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd");
    if ignored { None } else { covered_monitor(hwnd) }
}

/// Oberstes Hauptfenster in der Mitte eines Bildschirms.
fn window_at_center(m: &RECT) -> HWND {
    let center = POINT { x: (m.left + m.right) / 2, y: (m.top + m.bottom) / 2 };
    // SAFETY: liest nur, welches Fenster an einem Punkt liegt.
    unsafe { GetAncestor(WindowFromPoint(center), GA_ROOT) }
}

/// Beobachtet Größenänderungen dieser Fenster (leere Liste = aufhören).
fn watch(targets: Vec<isize>) {
    let current: Vec<isize> = WATCH.with_borrow(|list| list.iter().map(|(_, raw)| *raw).collect());
    if current == targets {
        return;
    }
    WATCH.with_borrow_mut(|list| {
        for (hook, _) in list.drain(..) {
            // SAFETY: Hook wurde in diesem Thread angelegt.
            unsafe {
                let _ = UnhookWinEvent(hook);
            }
        }
        for raw in targets {
            let mut pid = 0;
            // SAFETY: liest nur die Prozess-ID; Hook lauscht nur auf diesen Prozess.
            let hook = unsafe {
                GetWindowThreadProcessId(win32::from_raw(raw), Some(&mut pid));
                // Bereich DESTROY … LOCATIONCHANGE: geschlossen, versteckt, verschoben/vergrößert.
                SetWinEventHook(EVENT_OBJECT_DESTROY, EVENT_OBJECT_LOCATIONCHANGE, None, Some(on_window_change), pid, 0, WINEVENT_OUTOFCONTEXT)
            };
            if hook.0.is_null() {
                log::warn!("Spielmodus: Größenänderungen nicht beobachtbar");
            } else {
                list.push((hook, raw));
            }
        }
    });
}

unsafe extern "system" fn on_window_change(_hook: HWINEVENTHOOK, _event: u32, hwnd: HWND, id_object: i32, id_child: i32, _thread: u32, _time: u32) {
    let watched = WATCH.with_borrow(|list| list.iter().any(|(_, raw)| *raw == win32::to_raw(hwnd)));
    if id_object != OBJID_WINDOW.0 || id_child != CHILDID_SELF as i32 || !watched {
        return;
    }
    if covered_monitor(hwnd).is_none() {
        check_now(std::process::id()); // vielleicht ist ja ein anderes Fenster im Vollbild
    }
}

/// Bildschirm (HMONITOR), den das Fenster komplett bedeckt – oder `None`.
fn covered_monitor(hwnd: HWND) -> Option<isize> {
    let mut rect = RECT::default();
    let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
    // SAFETY: liest nur Position und Bildschirm eines Fensters; `info` hat die richtige Größe.
    unsafe {
        let monitor = MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST);
        let covers = IsWindowVisible(hwnd).as_bool()
            && GetMonitorInfoW(monitor, &mut info).as_bool()
            && GetWindowRect(hwnd, &mut rect).is_ok()
            && is_fullscreen(&rect, &info.rcMonitor, IsZoomed(hwnd).as_bool());
        covers.then_some(monitor.0 as isize)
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
