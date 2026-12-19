//! Theme am Glas-Fenster anwenden: Acrylic (Unschärfe) an/aus und wie stark es durchscheint,
//! Ecken (DWM). Die Tönung macht das CSS des Balkens (--glass-tint), damit sie auch ohne
//! Unschärfe bleibt.

use tauri::{AppHandle, Manager, Window};
use windows::Win32::Foundation::{COLORREF, HWND};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DWMWCP_ROUND, DWMWCP_ROUNDSMALL,
    DWM_WINDOW_CORNER_PREFERENCE,
};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, SetLayeredWindowAttributes, SetWindowLongPtrW, GWL_EXSTYLE, LWA_ALPHA, WS_EX_LAYERED,
};

use crate::theme::{Corners, Theme};

/// Nach einer Änderung in den Einstellungen: an allen Gläsern (Docks, Panels, Popups, Einstellungen).
pub fn apply(app: &AppHandle, theme: &Theme) {
    crate::panel_glass::configure(theme);
    crate::hyperglass::configure(theme);
    for dock in crate::docks::labels() {
        for label in [crate::docks::glass_label(&dock), crate::panel_glass::label_for(&dock)] {
            apply_label(app, &label, theme);
        }
    }
    for label in crate::window_glass::glass_labels() {
        apply_label(app, &label, theme);
    }
    crate::window_glass::apply(app, theme);
}

fn apply_label(app: &AppHandle, label: &str, theme: &Theme) {
    let Some(glass) = app.get_window(label) else {
        return; // Popup-Glas entsteht erst beim ersten Öffnen
    };
    match glass.hwnd() {
        Ok(handle) => apply_to(&glass, HWND(handle.0), theme),
        Err(err) => log::error!("Theme: Glas-Handle {label}: {err}"),
    }
}

/// Auch beim Erzeugen des Glas-Fensters (dock_window.rs).
pub fn apply_to(glass: &Window, hwnd: HWND, theme: &Theme) {
    if crate::hyperglass::handles(glass.label()) {
        // Prisma zeichnet dieses Glas selbst (Bildschirm mitlesen) – kein Acrylic.
        if let Err(err) = window_vibrancy::clear_acrylic(glass) {
            log::warn!("Theme: Acrylic aus: {err}");
        }
        crate::hyperglass::prepare(hwnd);
        return;
    }
    match theme.blur_alpha() {
        // 0 %: Acrylic ganz aus – kein Weichzeichner, keine GPU-Arbeit dafür.
        None => {
            if let Err(err) = window_vibrancy::clear_acrylic(glass) {
                log::warn!("Theme: Acrylic aus: {err}");
            }
        }
        Some(alpha) => {
            if let Err(err) = window_vibrancy::apply_acrylic(glass, Some(theme.acrylic_rgba())) {
                log::error!("Theme: Acrylic: {err}");
            }
            set_opacity(hwnd, alpha);
        }
    }
    set_corners(hwnd, theme.corners);
}

/// Ganzes Glas-Fenster durchscheinen lassen: weniger = mehr scharfer Hintergrund.
fn set_opacity(hwnd: HWND, alpha: u8) {
    // SAFETY: eigenes Fenster; nur das Layered-Bit wird ergänzt.
    let result = unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | WS_EX_LAYERED.0 as isize);
        SetLayeredWindowAttributes(hwnd, COLORREF(0), alpha, LWA_ALPHA)
    };
    if let Err(err) = result {
        log::warn!("Theme: Glas-Durchsichtigkeit: {err}");
    }
}

fn set_corners(hwnd: HWND, corners: Corners) {
    let corner: DWM_WINDOW_CORNER_PREFERENCE = match corners {
        Corners::Round => DWMWCP_ROUND,
        Corners::Small => DWMWCP_ROUNDSMALL,
        Corners::Square => DWMWCP_DONOTROUND,
    };
    // SAFETY: Zeiger auf eine lokale Variable mit passender Größe.
    let result = unsafe {
        DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE, &corner as *const _ as *const _, std::mem::size_of_val(&corner) as u32)
    };
    if let Err(err) = result {
        log::warn!("Ecken des Glases: {err}");
    }
}
