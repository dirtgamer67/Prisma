//! Alle Bildschirme auflisten (Fläche, Arbeitsbereich, Skalierung) und kleine Rechnungen
//! dazu. Nutzen Dock UND Wächter (taskbar.rs).

use windows::core::BOOL;
use windows::Win32::Foundation::{LPARAM, RECT};
use windows::Win32::Graphics::Gdi::{EnumDisplayMonitors, GetMonitorInfoW, HDC, HMONITOR, MONITORINFO};
use windows::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};

/// `MONITORINFOF_PRIMARY` aus der Windows-API.
const PRIMARY_FLAG: u32 = 1;

#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Monitor {
    /// HMONITOR als Zahl (gilt, solange der Bildschirm angeschlossen ist).
    pub handle: isize,
    /// Ganze Fläche in echten Pixeln.
    pub rect: RECT,
    /// Arbeitsbereich (ohne Taskleisten/AppBars).
    pub work: RECT,
    pub primary: bool,
    /// Skalierung (1.0 = 100 %).
    pub scale: f64,
}

/// Alle Bildschirme: zuerst der Hauptbildschirm, dann von links nach rechts.
pub fn all() -> Vec<Monitor> {
    let mut list: Vec<Monitor> = Vec::new();
    // SAFETY: Der Rückruf bekommt einen Zeiger auf `list`, die während des Aufrufs lebt.
    let _ = unsafe { EnumDisplayMonitors(None, None, Some(collect), LPARAM(&mut list as *mut Vec<Monitor> as isize)) };
    order(&mut list);
    list
}

unsafe extern "system" fn collect(monitor: HMONITOR, _dc: HDC, _rect: *mut RECT, data: LPARAM) -> BOOL {
    // SAFETY: `data` ist der Zeiger auf die Liste aus `all()`.
    let list = unsafe { &mut *(data.0 as *mut Vec<Monitor>) };
    let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
    let (mut dpi_x, mut dpi_y) = (96u32, 96u32);
    // SAFETY: `info` hat die richtige Größe eingetragen; die DPI-Werte sind lokale Variablen.
    unsafe {
        if GetMonitorInfoW(monitor, &mut info).as_bool() {
            let scale = if GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y).is_ok() { dpi_x as f64 / 96.0 } else { 1.0 };
            list.push(Monitor {
                handle: monitor.0 as isize,
                rect: info.rcMonitor,
                work: info.rcWork,
                primary: info.dwFlags & PRIMARY_FLAG != 0,
                scale,
            });
        }
    }
    BOOL(1) // weiter aufzählen
}

/// Hauptbildschirm zuerst, die anderen von links nach rechts (bei gleicher Höhe: oben zuerst).
pub fn order(list: &mut [Monitor]) {
    list.sort_by_key(|m| (!m.primary, m.rect.left, m.rect.top));
}

/// Arbeitsbereich, wenn unten `reserve_px` Pixel für das Dock frei bleiben.
pub fn reserved_area(monitor: &RECT, reserve_px: i32) -> RECT {
    RECT { bottom: monitor.bottom - reserve_px.max(0), ..*monitor }
}

/// Arbeitsbereich, den eine sichtbare Taskleiste `bar` übrig lässt (sie liegt an einer Kante).
/// Liegt die Leiste gar nicht auf dem Bildschirm, bleibt der ganze Bildschirm.
pub fn work_without_bar(monitor: &RECT, bar: &RECT) -> RECT {
    let overlaps = bar.left < monitor.right && bar.right > monitor.left && bar.top < monitor.bottom && bar.bottom > monitor.top;
    if !overlaps {
        return *monitor;
    }
    let horizontal = bar.right - bar.left >= bar.bottom - bar.top;
    match (horizontal, bar.top <= monitor.top, bar.left <= monitor.left) {
        (true, true, _) => RECT { top: bar.bottom, ..*monitor },
        (true, false, _) => RECT { bottom: bar.top, ..*monitor },
        (false, _, true) => RECT { left: bar.right, ..*monitor },
        (false, _, false) => RECT { right: bar.left, ..*monitor },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rect(left: i32, top: i32, right: i32, bottom: i32) -> RECT {
        RECT { left, top, right, bottom }
    }

    fn monitor(left: i32, top: i32, primary: bool) -> Monitor {
        Monitor { handle: left as isize, rect: rect(left, top, left + 100, top + 100), work: rect(0, 0, 0, 0), primary, scale: 1.0 }
    }

    #[test]
    fn hauptbildschirm_zuerst_dann_von_links() {
        let mut list = vec![monitor(3840, 78, false), monitor(0, 0, true), monitor(-1920, 465, false)];
        order(&mut list);
        let lefts: Vec<i32> = list.iter().map(|m| m.rect.left).collect();
        assert_eq!(lefts, vec![0, -1920, 3840]);
    }

    #[test]
    fn platz_unten_freihalten() {
        assert_eq!(reserved_area(&rect(0, 0, 1920, 1080), 76), rect(0, 0, 1920, 1004));
        assert_eq!(reserved_area(&rect(0, 0, 1920, 1080), -5), rect(0, 0, 1920, 1080));
    }

    #[test]
    fn taskleiste_an_jeder_kante() {
        let m = rect(-1920, 465, 0, 1545);
        assert_eq!(work_without_bar(&m, &rect(-1920, 1497, 0, 1545)), rect(-1920, 465, 0, 1497)); // unten
        assert_eq!(work_without_bar(&m, &rect(-1920, 465, 0, 513)), rect(-1920, 513, 0, 1545)); // oben
        assert_eq!(work_without_bar(&m, &rect(-1920, 465, -1872, 1545)), rect(-1872, 465, 0, 1545)); // links
        assert_eq!(work_without_bar(&m, &rect(-48, 465, 0, 1545)), rect(-1920, 465, -48, 1545)); // rechts
        assert_eq!(work_without_bar(&m, &rect(100, 100, 300, 148)), m); // anderer Bildschirm
    }
}
