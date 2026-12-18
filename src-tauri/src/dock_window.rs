//! Das Dock besteht aus zwei Fenstern:
//! - "main": durchsichtig, zeigt Icons und Uhr (WebView). Über eine Fensterregion
//!   ist nur der Balken klickbar – daneben gehen Klicks zu den Fenstern dahinter.
//! - "glass": ohne Inhalt, genau so groß wie der Balken, mit Acrylic-Glas.
//!   So können Icons beim Hovern über den Glasbalken hinauswachsen.

use std::sync::Mutex;

use serde::Deserialize;
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewWindow, Window};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Dwm::{
    DwmSetWindowAttribute, DWMWA_WINDOW_CORNER_PREFERENCE, DWMWCP_DONOTROUND, DWMWCP_ROUND, DWMWCP_ROUNDSMALL,
    DWM_WINDOW_CORNER_PREFERENCE,
};
use windows::Win32::Graphics::Gdi::{CombineRgn, CreateRectRgn, DeleteObject, SetWindowRgn, HRGN, RGN_OR};

use crate::{appbar, taskbar, thumbnails};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, PostMessageW, SetWindowLongPtrW, SetWindowPos, GWL_EXSTYLE, SWP_NOACTIVATE,
    SWP_SHOWWINDOW, WM_NCACTIVATE, WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW,
};

pub const DOCK_LABEL: &str = "main";
pub const GLASS_LABEL: &str = "glass";
/// Höhe des Dock-Fensters (logische Pixel) – inklusive Platz für Fenster-Vorschau.
const DOCK_HEIGHT: f64 = 420.0;
/// Untere Zone (logische Pixel), in der vergrößerte Icons und Namen Platz haben.
const MAGNIFY_ZONE: f64 = 190.0;
/// So viel Platz (logische Pixel) hält Prisma unten frei, wenn es die Taskleiste ersetzt:
/// Balken 64 + Abstand unten 6 + Luft nach oben 6.
const RESERVED_HEIGHT: f64 = 76.0;

/// Zuletzt gemeldetes Layout – um es nach dem Spielmodus wiederherzustellen.
static LAST_LAYOUT: Mutex<Option<(BarRect, bool, Vec<BarRect>)>> = Mutex::new(None);
/// Zuletzt gesetzte Fensterregion.
static LAST_REGION: Mutex<Option<RegionShape>> = Mutex::new(None);

/// Position des Balkens im Dock-Fenster, in CSS-Pixeln (kommt von der Oberfläche).
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct BarRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Richtet beide Fenster ein und zeigt das Dock.
pub fn setup(app: &AppHandle, replace_taskbar: bool, reserve_space: bool) -> Result<(), String> {
    let dock = dock_window(app)?;
    let scale = dock.scale_factor().map_err(|e| format!("Skalierung: {e}"))?;
    // Platz unten nur freihalten, wenn gewünscht – sonst rutschen Fenster beim Start weg.
    let reserve = if reserve_space { (RESERVED_HEIGHT * scale).round() as i32 } else { 0 };
    if replace_taskbar && let Err(err) = taskbar::hide(reserve) {
        log::error!("Taskleiste ausblenden: {err}");
    }
    let dock_hwnd = HWND(dock.hwnd().map_err(|e| format!("Dock-Handle: {e}"))?.0); // Tauri nutzt eine ältere windows-Crate
    // Nie aktiv werden: Klicks aufs Dock nehmen der aktuellen App nicht den Fokus weg.
    make_tool_window(dock_hwnd, true);
    // Bis die Oberfläche ihre Maße meldet: nichts klickbar. Sonst "fängt" das große,
    // unsichtbare Fenster beim Start die Maus und die Icons bleiben vergrößert.
    // SAFETY: eigenes Fenster; die Region gehört danach Windows.
    unsafe { SetWindowRgn(dock_hwnd, Some(RegionShape::Empty.create()), false) };
    // SAFETY: Dock-Fenster wurde in diesem (Haupt-)Thread erzeugt.
    unsafe { crate::stay_visible::keep_restored(dock_hwnd, "Dock") };
    place_at_bottom(&dock)?;
    create_glass_window(app)?;
    if replace_taskbar {
        // AppBar ist das Dock-Fenster, NICHT das Glas: Das Glas wird beim Hovern ständig
        // verschoben, und jede Bewegung einer AppBar wertet Windows aufwendig aus.
        // SAFETY: Dock-Fenster wurde in diesem (Haupt-)Thread erzeugt.
        unsafe { forward_appbar_messages(dock_hwnd) };
        if let Err(err) = appbar::register(app, dock_hwnd, reserve) {
            log::error!("AppBar anmelden: {err}");
        }
    }
    dock.show().map_err(|e| format!("Dock anzeigen: {e}"))?;
    Ok(())
}

/// Wird von der Oberfläche aufgerufen, wenn sich der Balken ändert oder gehovert wird.
/// `panels`: offene Panels über dem Balken (Fenster-Vorschau, Songtext), die klickbar sein müssen.
pub fn update_layout(app: &AppHandle, bar: BarRect, expanded: bool, panels: Vec<BarRect>) -> Result<(), String> {
    if let Ok(mut last) = LAST_LAYOUT.lock() {
        *last = Some((bar, expanded, panels.clone()));
    }
    let hidden = appbar::is_fullscreen();
    let dock = dock_window(app)?;
    let glass = glass_window(app)?;
    let scale = dock.scale_factor().map_err(|e| format!("Skalierung: {e}"))?;
    let pos = dock.outer_position().map_err(|e| format!("Dock-Position: {e}"))?;
    let size = dock.outer_size().map_err(|e| format!("Dock-Größe: {e}"))?;
    let dock_hwnd = HWND(dock.hwnd().map_err(|e| format!("Dock-Handle: {e}"))?.0); // Tauri nutzt eine ältere windows-Crate
    let glass_hwnd = HWND(glass.hwnd().map_err(|e| format!("Glas-Handle: {e}"))?.0); // Tauri nutzt eine ältere windows-Crate

    let px = |v: f64| (v * scale).round() as i32;
    let (x, y, w, h) = (px(bar.x), px(bar.y), px(bar.width), px(bar.height));
    let mut panel_rects = [None; MAX_PANELS];
    for (slot, p) in panel_rects.iter_mut().zip(&panels) {
        *slot = Some((px(p.x), px(p.y), px(p.x + p.width), px(p.y + p.height)));
    }

    // Region nur setzen, wenn sie sich ändert: SetWindowRgn zeichnet das ganze
    // Fenster neu – bei jedem Bild der Hover-Animation wäre das viel zu teuer.
    let shape = if hidden {
        RegionShape::Empty
    } else if expanded {
        RegionShape::Expanded {
            zone_top: size.height as i32 - px(MAGNIFY_ZONE),
            width: size.width as i32,
            height: size.height as i32,
            panels: panel_rects,
        }
    } else {
        RegionShape::Bar { rect: (x - 2, y - 2, x + w + 2, y + h + 2), panels: panel_rects }
    };
    let changed = LAST_REGION.lock().map(|mut last| last.replace(shape) != Some(shape)).unwrap_or(true);

    // SAFETY: Handles gehören zu unseren Fenstern; die Region gehört danach Windows.
    unsafe {
        if changed && SetWindowRgn(dock_hwnd, Some(shape.create()), true) == 0 {
            return Err("SetWindowRgn fehlgeschlagen".into());
        }
        // Glas genau unter den Balken legen, direkt hinter das Dock-Fenster.
        // Im Spielmodus bleibt es versteckt.
        let show = if hidden { SWP_NOACTIVATE } else { SWP_NOACTIVATE | SWP_SHOWWINDOW };
        SetWindowPos(glass_hwnd, Some(dock_hwnd), pos.x + x, pos.y + y, w, h, show)
            .map_err(|e| format!("Glas positionieren: {e}"))?;
    }
    Ok(())
}

/// Spielmodus an/aus. Das Dock-Fenster wird dabei NICHT versteckt (WebView2 zeichnet
/// danach nicht mehr neu), sondern bekommt über `update_layout` eine leere Region.
pub fn set_visible(app: &AppHandle, visible: bool) -> Result<(), String> {
    let glass = glass_window(app)?;
    if visible {
        // Sicherheitsnetz: falls das Dock in der Zwischenzeit minimiert wurde.
        for window in [dock_window(app)?.as_ref().window(), glass.clone()] {
            if let Ok(handle) = window.hwnd() {
                crate::stay_visible::restore_if_minimized(HWND(handle.0));
            }
        }
    }
    if !visible {
        glass.hide().map_err(|e| format!("Glas verstecken: {e}"))?;
    }
    let last = LAST_LAYOUT.lock().map_err(|_| "Layout gesperrt".to_string())?.to_owned();
    match last {
        Some((bar, expanded, panels)) => update_layout(app, bar, expanded, panels),
        None => Ok(()), // Oberfläche hat noch kein Layout gemeldet
    }
}

/// Live-Miniaturen ins Dock-Fenster legen (Fenster-Vorschau).
pub fn show_thumbnails(app: &AppHandle, rects: &[thumbnails::ThumbRect]) -> Result<(), String> {
    if appbar::is_fullscreen() {
        return Ok(());
    }
    let dock = dock_window(app)?;
    let scale = dock.scale_factor().map_err(|e| format!("Skalierung: {e}"))?;
    let hwnd = HWND(dock.hwnd().map_err(|e| format!("Dock-Handle: {e}"))?.0); // Tauri nutzt eine ältere windows-Crate
    thumbnails::show(hwnd, scale, rects)
}

/// Höchstens so viele Panels gleichzeitig (Fenster-Vorschau + Songtext).
const MAX_PANELS: usize = 2;
/// Rechteck in echten Pixeln: links, oben, rechts, unten.
type Rect = (i32, i32, i32, i32);

/// Form des klickbaren Bereichs des Dock-Fensters (echte Pixel).
#[derive(Debug, Clone, Copy, PartialEq)]
enum RegionShape {
    /// Spielmodus: nichts sichtbar, Klicks gehen durch.
    Empty,
    /// Nur der Balken + offene Panels.
    Bar { rect: Rect, panels: [Option<Rect>; MAX_PANELS] },
    /// Beim Hovern: Vergrößerungszone über die ganze Breite + offene Panels.
    Expanded { zone_top: i32, width: i32, height: i32, panels: [Option<Rect>; MAX_PANELS] },
}

impl RegionShape {
    /// Erzeugt die Windows-Region. Sie gehört danach dem Fenster (SetWindowRgn).
    unsafe fn create(self) -> HRGN {
        // SAFETY: nur Regionen erzeugen/verknüpfen; das Hilfs-Rechteck wird freigegeben.
        unsafe {
            let (base, panels) = match self {
                Self::Empty => return CreateRectRgn(0, 0, 0, 0),
                Self::Bar { rect: (l, t, r, b), panels } => (CreateRectRgn(l, t, r, b), panels),
                Self::Expanded { zone_top, width, height, panels } => (CreateRectRgn(0, zone_top, width, height), panels),
            };
            for (l, t, r, b) in panels.into_iter().flatten() {
                let extra = CreateRectRgn(l, t, r, b);
                CombineRgn(Some(base), Some(base), Some(extra), RGN_OR);
                let _ = DeleteObject(extra.into());
            }
            base
        }
    }
}

fn dock_window(app: &AppHandle) -> Result<WebviewWindow, String> {
    app.get_webview_window(DOCK_LABEL).ok_or_else(|| "Dock-Fenster fehlt".to_string())
}

fn glass_window(app: &AppHandle) -> Result<Window, String> {
    app.get_window(GLASS_LABEL).ok_or_else(|| "Glas-Fenster fehlt".to_string())
}

/// Unten über die volle Breite des Hauptbildschirms: am Bildschirmrand, wenn Prisma
/// die Taskleiste ersetzt, sonst direkt über der Taskleiste.
fn place_at_bottom(dock: &WebviewWindow) -> Result<(), String> {
    let (monitor, work_area) = taskbar::primary_monitor()?;
    let work = if taskbar::is_replacing() { monitor } else { work_area };
    let scale = dock.scale_factor().map_err(|e| format!("Skalierung: {e}"))?;
    let height = (DOCK_HEIGHT * scale).round() as i32;
    let width = work.right - work.left;
    dock.set_size(PhysicalSize::new(width as u32, height as u32)).map_err(|e| format!("Dock-Größe: {e}"))?;
    dock.set_position(PhysicalPosition::new(work.left, work.bottom - height)).map_err(|e| format!("Dock-Position: {e}"))?;
    Ok(())
}

fn create_glass_window(app: &AppHandle) -> Result<(), String> {
    let glass = tauri::window::WindowBuilder::new(app, GLASS_LABEL)
        .title("Prisma Glas")
        .decorations(false)
        .transparent(true)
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
    if let Err(err) = window_vibrancy::apply_acrylic(&glass, Some(theme.acrylic_rgba())) {
        log::error!("Acrylic nicht verfügbar: {err}");
    }
    set_corners(hwnd, theme.corners);
    // SAFETY: Fenster wurde gerade in diesem Thread erzeugt.
    unsafe {
        keep_active_look(hwnd);
        crate::stay_visible::keep_restored(hwnd, "Glas");
    }
    Ok(())
}

/// Theme sofort am Glas-Fenster anwenden (Tönung des Acrylics, Ecken).
pub fn apply_theme(app: &AppHandle, theme: &crate::theme::Theme) {
    let Some(glass) = app.get_window(GLASS_LABEL) else {
        log::error!("Theme: Glas-Fenster fehlt");
        return;
    };
    if let Err(err) = window_vibrancy::apply_acrylic(&glass, Some(theme.acrylic_rgba())) {
        log::error!("Theme: Acrylic: {err}");
    }
    match glass.hwnd() {
        Ok(handle) => set_corners(HWND(handle.0), theme.corners),
        Err(err) => log::error!("Theme: Glas-Handle: {err}"),
    }
}

fn set_corners(hwnd: HWND, corners: crate::theme::Corners) {
    use crate::theme::Corners;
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

/// Leitet Windows' AppBar-Nachrichten an `appbar.rs` weiter.
///
/// SAFETY: Muss im Thread aufgerufen werden, der das Fenster erzeugt hat.
unsafe fn forward_appbar_messages(hwnd: HWND) {
    unsafe extern "system" fn subclass(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM, _id: usize, _data: usize) -> LRESULT {
        if appbar::handle_message(msg, wparam, lparam) {
            return LRESULT(0);
        }
        // SAFETY: Weiterleitung an die normale Fensterprozedur.
        unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
    }
    // SAFETY: siehe Funktionskommentar.
    if !unsafe { SetWindowSubclass(hwnd, Some(subclass), 2, 0) }.as_bool() {
        log::warn!("Dock-Fenster: AppBar-Nachrichten nicht empfangbar");
    }
}

/// Nicht in der Taskleiste und nicht in Alt+Tab: Werkzeugfenster-Stil.
fn make_tool_window(hwnd: HWND, no_activate: bool) {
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
