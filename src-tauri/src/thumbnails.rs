//! Fenster-Vorschau: Live-Miniaturen über den DWM (Desktop Window Manager).
//!
//! Wir fotografieren nichts ab. Wir sagen Windows nur: "Zeig Fenster X verkleinert
//! an dieser Stelle im Dock-Fenster" – Windows malt die Miniatur dann selbst und
//! hält sie live aktuell (auch Videos laufen weiter). Die Oberfläche zeichnet nur
//! den Rahmen drumherum und meldet, wohin die Miniaturen gehören.

use std::collections::HashMap;
use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::Mutex;

use serde::{Deserialize, Serialize};
use windows::Win32::Foundation::{HWND, RECT};
use windows::Win32::Graphics::Dwm::{
    DwmRegisterThumbnail, DwmUnregisterThumbnail, DwmUpdateThumbnailProperties, DWM_THUMBNAIL_PROPERTIES, DWM_TNP_OPACITY,
    DWM_TNP_RECTDESTINATION, DWM_TNP_SOURCECLIENTAREAONLY, DWM_TNP_VISIBLE,
};
use windows::Win32::UI::WindowsAndMessaging::{GetWindowPlacement, GetWindowRect, GetWindowTextW, IsIconic, WINDOWPLACEMENT};

use crate::win32;

/// Ein Fenster für die Vorschau: Titel und Seitenverhältnis.
#[derive(Debug, Serialize)]
pub struct WindowPreview {
    pub hwnd: isize,
    pub title: String,
    pub width: i32,
    pub height: i32,
}

/// Wohin die Miniatur von `hwnd` soll – in CSS-Pixeln im Dock-Fenster.
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct ThumbRect {
    pub hwnd: isize,
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Angemeldete Miniaturen: Quellfenster → DWM-Handle.
static THUMBS: Mutex<Option<HashMap<isize, isize>>> = Mutex::new(None);
/// Dock-Fenster, in dem die Miniaturen gerade liegen.
static DEST: AtomicIsize = AtomicIsize::new(0);

/// Titel und Größe der Fenster (minimierte: Größe vor dem Minimieren).
pub fn describe(windows: &[isize]) -> Vec<WindowPreview> {
    windows
        .iter()
        .map(|&raw| {
            let hwnd = win32::from_raw(raw);
            let (width, height) = window_size(hwnd);
            WindowPreview { hwnd: raw, title: window_title(hwnd), width, height }
        })
        .collect()
}

/// Zeigt genau diese Miniaturen (alte, nicht mehr gewünschte werden entfernt).
pub fn show(dock: HWND, scale: f64, rects: &[ThumbRect]) -> Result<(), String> {
    let mut guard = THUMBS.lock().map_err(|_| "Miniaturen gesperrt".to_string())?;
    let thumbs = guard.get_or_insert_with(HashMap::new);
    // Miniaturen gehören zu einem Dock-Fenster: Vorschau jetzt in einem anderen Dock → alte weg.
    if DEST.swap(win32::to_raw(dock), Ordering::Relaxed) != win32::to_raw(dock) {
        for (_, thumb) in thumbs.drain() {
            unregister(thumb);
        }
    }

    let wanted: Vec<isize> = rects.iter().map(|r| r.hwnd).collect();
    thumbs.retain(|source, thumb| {
        let keep = wanted.contains(source);
        if !keep {
            unregister(*thumb);
        }
        keep
    });

    for rect in rects {
        let thumb = match thumbs.get(&rect.hwnd) {
            Some(&thumb) => thumb,
            // SAFETY: beide Fenster existieren; das Handle merken wir uns zum Abmelden.
            None => match unsafe { DwmRegisterThumbnail(dock, win32::from_raw(rect.hwnd)) } {
                Ok(thumb) => {
                    thumbs.insert(rect.hwnd, thumb);
                    thumb
                }
                Err(err) => {
                    log::warn!("Miniatur für Fenster {} nicht möglich: {err}", rect.hwnd);
                    continue;
                }
            },
        };
        let props = DWM_THUMBNAIL_PROPERTIES {
            dwFlags: DWM_TNP_RECTDESTINATION | DWM_TNP_VISIBLE | DWM_TNP_OPACITY | DWM_TNP_SOURCECLIENTAREAONLY,
            rcDestination: to_physical(rect, scale),
            opacity: 255,
            fVisible: true.into(),
            fSourceClientAreaOnly: false.into(),
            ..Default::default()
        };
        // SAFETY: `thumb` ist ein gültiges, von uns angemeldetes Handle.
        if let Err(err) = unsafe { DwmUpdateThumbnailProperties(thumb, &props) } {
            log::warn!("Miniatur verschieben: {err}");
        }
    }
    Ok(())
}

/// Entfernt alle Miniaturen (Vorschau zu, Spielmodus …).
pub fn hide_all() {
    match THUMBS.lock() {
        Ok(mut guard) => {
            if let Some(thumbs) = guard.as_mut() {
                thumbs.drain().for_each(|(_, thumb)| unregister(thumb));
            }
        }
        Err(_) => log::error!("Miniaturen gesperrt – nicht entfernt"),
    }
}

fn unregister(thumb: isize) {
    // SAFETY: Handle stammt von DwmRegisterThumbnail.
    if let Err(err) = unsafe { DwmUnregisterThumbnail(thumb) } {
        log::warn!("Miniatur abmelden: {err}");
    }
}

fn window_title(hwnd: HWND) -> String {
    let mut buffer = [0u16; 256];
    // SAFETY: Puffer mit fester Länge.
    let len = unsafe { GetWindowTextW(hwnd, &mut buffer) }.max(0) as usize;
    String::from_utf16_lossy(&buffer[..len])
}

fn window_size(hwnd: HWND) -> (i32, i32) {
    let mut rect = RECT::default();
    // SAFETY: liest nur Größe/Platzierung eines Fensters.
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let mut placement = WINDOWPLACEMENT { length: std::mem::size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
            if GetWindowPlacement(hwnd, &mut placement).is_ok() {
                rect = placement.rcNormalPosition;
            }
        } else if let Err(err) = GetWindowRect(hwnd, &mut rect) {
            log::debug!("Fenstergröße unbekannt: {err}");
        }
    }
    ((rect.right - rect.left).max(1), (rect.bottom - rect.top).max(1))
}

/// CSS-Pixel → echte Bildschirmpixel.
fn to_physical(rect: &ThumbRect, scale: f64) -> RECT {
    let px = |v: f64| (v * scale).round() as i32;
    RECT { left: px(rect.x), top: px(rect.y), right: px(rect.x + rect.width), bottom: px(rect.y + rect.height) }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn css_rect_is_scaled_to_physical_pixels() {
        let rect = ThumbRect { hwnd: 1, x: 10.0, y: 20.0, width: 100.0, height: 50.0 };
        let physical = to_physical(&rect, 1.5);
        assert_eq!((physical.left, physical.top, physical.right, physical.bottom), (15, 30, 165, 105));
    }
}
