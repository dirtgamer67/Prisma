//! Eine Bildschirmaufnahme pro Bildschirm. Beim Start und nach jedem Bildschirmwechsel
//! (`docks::rearrange`) wird die Liste abgeglichen: neue Bildschirme bekommen eine Aufnahme,
//! abgesteckte verlieren ihre.

use std::collections::HashMap;
use std::sync::Mutex;

use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, HMONITOR, MONITORINFO};

use super::capture;

/// Aufnahmen nach Bildschirm-Handle.
static CAPTURES: Mutex<Option<HashMap<isize, CaptureHandle>>> = Mutex::new(None);

struct CaptureHandle(#[allow(dead_code)] capture::Capture);
// SAFETY: Die Aufnahme-Objekte sind WinRT-„agile“ Objekte; sie werden nur gehalten und am Ende verworfen.
unsafe impl Send for CaptureHandle {}

/// Aufnahmen an die angeschlossenen Bildschirme anpassen. Gibt zurück, wie viele laufen.
pub fn sync() -> usize {
    let Ok(mut slot) = CAPTURES.lock() else { return 0 };
    let captures = slot.get_or_insert_with(HashMap::new);
    let monitors = crate::monitors::all();
    captures.retain(|handle, _| monitors.iter().any(|m| m.handle == *handle));
    for monitor in &monitors {
        if captures.contains_key(&monitor.handle) {
            continue;
        }
        let handle = monitor.handle;
        let on_frame = move |small| super::frame_arrived(handle, small, origin(handle));
        match capture::start(HMONITOR(handle as *mut _), super::gap_ms(), on_frame) {
            Ok(capture) => {
                captures.insert(handle, CaptureHandle(capture));
            }
            Err(err) => log::error!("Bildschirm bei x={} nicht mitlesbar: {err}", monitor.rect.left),
        }
    }
    captures.len()
}

/// Linke obere Ecke des Bildschirms (kann sich nach einem Umordnen ändern, deshalb pro Bild).
fn origin(handle: isize) -> (i32, i32) {
    let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
    // SAFETY: `info` ist lokal und hat die richtige Größe; ein ungültiges Handle liefert nur false.
    let _ = unsafe { GetMonitorInfoW(HMONITOR(handle as *mut _), &mut info) };
    (info.rcMonitor.left, info.rcMonitor.top)
}
