//! Ein Dock besteht aus zwei Fenstern (pro Bildschirm, siehe docks.rs):
//! - Dock-Fenster ("main" bzw. "dock-1" …): durchsichtig, zeigt Icons und Uhr (WebView).
//!   Über eine Fensterregion ist nur der Balken klickbar – daneben gehen Klicks zu den
//!   Fenstern dahinter.
//! - Glas-Fenster ("glass" bzw. "glass-1" …): ohne Inhalt, genau so groß wie der Balken,
//!   mit Acrylic-Glas. So können Icons beim Hovern über den Glasbalken hinauswachsen.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use serde::Deserialize;
use tauri::{AppHandle, Manager, PhysicalPosition, PhysicalSize, WebviewWindow, Window};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::Graphics::Gdi::{CombineRgn, CreateRectRgn, DeleteObject, SetWindowRgn, HRGN, RGN_OR};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{SetWindowPos, SWP_NOACTIVATE, SWP_SHOWWINDOW};

use crate::monitors::Monitor;
use crate::{appbar, dock_glass, docks, taskbar, thumbnails, win32};

pub const DOCK_LABEL: &str = "main";
pub const GLASS_LABEL: &str = "glass";
/// Höhe des Dock-Fensters (logische Pixel) – inklusive Platz für Fenster-Vorschau.
const DOCK_HEIGHT: f64 = 500.0;
/// Untere Zone (logische Pixel), in der vergrößerte Icons und Namen Platz haben.
const MAGNIFY_ZONE: f64 = 190.0;
/// Luft um die Klickfläche der Panels für das Überschwingen der Blase (CSS-Pixel, bubble.ts).
const PANEL_OVERSHOOT: f64 = 28.0;
/// So viel Platz (logische Pixel) hält Prisma unten frei, wenn es die Taskleiste ersetzt:
/// Balken 64 + Abstand unten 6 + Luft nach oben 6.
pub const RESERVED_HEIGHT: f64 = 76.0;

type Layout = (BarRect, bool, Vec<BarRect>);
/// Zuletzt gemeldetes Layout pro Dock – um es nach dem Spielmodus wiederherzustellen.
static LAST_LAYOUT: LazyLock<Mutex<HashMap<String, Layout>>> = LazyLock::new(Default::default);
/// Zuletzt gesetzte Fensterregion pro Dock.
static LAST_REGION: LazyLock<Mutex<HashMap<String, RegionShape>>> = LazyLock::new(Default::default);

/// Position des Balkens im Dock-Fenster, in CSS-Pixeln (kommt von der Oberfläche).
#[derive(Debug, Clone, Copy, Deserialize)]
pub struct BarRect {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
}

/// Richtet ein (noch unsichtbares) Dock-Fenster auf `monitor` ein und legt sein Glas an.
pub fn prepare(app: &AppHandle, dock: &WebviewWindow, monitor: &Monitor, glass_label: &str) -> Result<HWND, String> {
    let hwnd = HWND(dock.hwnd().map_err(|e| format!("Dock-Handle: {e}"))?.0); // Tauri nutzt eine ältere windows-Crate
    // Nie aktiv werden: Klicks aufs Dock nehmen der aktuellen App nicht den Fokus weg.
    dock_glass::make_tool_window(hwnd, true);
    // Bis die Oberfläche ihre Maße meldet: nichts klickbar. Sonst "fängt" das große,
    // unsichtbare Fenster beim Start die Maus und die Icons bleiben vergrößert.
    // SAFETY: eigenes Fenster; die Region gehört danach Windows.
    unsafe { SetWindowRgn(hwnd, Some(RegionShape::Empty.create()), false) };
    let raw = win32::to_raw(hwnd);
    dock_glass::on_main_thread(app, move || {
        // SAFETY: läuft im Haupt-Thread, der das Dock-Fenster erzeugt hat.
        unsafe {
            crate::stay_visible::keep_restored(win32::from_raw(raw), "Dock");
            docks::watch_display_changes(win32::from_raw(raw));
        }
    });
    place(dock, monitor)?;
    dock_glass::create(app, glass_label)?;
    crate::panel_glass::create(app, dock.label())?;
    Ok(hwnd)
}

/// Unten über die volle Breite des Bildschirms: am Bildschirmrand, wenn Prisma
/// die Taskleiste ersetzt, sonst direkt über der Taskleiste.
pub fn place(dock: &WebviewWindow, monitor: &Monitor) -> Result<(), String> {
    let work = if taskbar::is_replacing() { monitor.rect } else { monitor.work };
    // Erst auf den Bildschirm schieben: dort gilt dessen Skalierung (Windows passt die Größe an).
    dock.set_position(PhysicalPosition::new(work.left, work.top)).map_err(|e| format!("Dock-Position: {e}"))?;
    let height = (DOCK_HEIGHT * monitor.scale).round() as i32;
    let width = work.right - work.left;
    dock.set_size(PhysicalSize::new(width as u32, height as u32)).map_err(|e| format!("Dock-Größe: {e}"))?;
    dock.set_position(PhysicalPosition::new(work.left, work.bottom - height)).map_err(|e| format!("Dock-Position: {e}"))?;
    Ok(())
}

/// Dock wurde entfernt (Bildschirm abgesteckt): gemerkte Werte vergessen.
pub fn forget(label: &str) {
    if let Ok(mut map) = LAST_LAYOUT.lock() {
        map.remove(label);
    }
    if let Ok(mut map) = LAST_REGION.lock() {
        map.remove(label);
    }
}

/// Wird von der Oberfläche aufgerufen, wenn sich der Balken ändert oder gehovert wird.
/// `panels`: offene Panels über dem Balken (Fenster-Vorschau, Songtext), die klickbar sein müssen.
/// `glass`: Panels, wie sie gerade zu sehen sind (Blasen-Animation) – das Glas folgt ihnen, die
/// klickbare Fläche bleibt in voller Größe. `None` = Glas genau hinter `panels`.
pub fn update_layout(
    app: &AppHandle,
    dock: &WebviewWindow,
    bar: BarRect,
    expanded: bool,
    panels: Vec<BarRect>,
    glass: Option<Vec<BarRect>>,
    neck: Option<crate::neck_glass::NeckScene>,
) -> Result<(), String> {
    let label = dock.label().to_string();
    if let Ok(mut last) = LAST_LAYOUT.lock() {
        last.insert(label.clone(), (bar, expanded, panels.clone()));
    }
    let hidden = docks::is_hidden(&label);
    // Ohne Maus darüber (und im Spielmodus) darf das Dock Speicher freigeben.
    crate::webview_memory::set_saving(dock, hidden || !expanded);
    let glass_rects = glass;
    let glass = glass_window(app, &docks::glass_label(&label))?;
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
    // Die Klickfläche bekommt rundum Luft: Panels schwingen beim Öffnen als Blase kurz über
    // ihre Endgröße hinaus (bubble.ts) und würden sonst am Rand abgeschnitten.
    let pad = px(PANEL_OVERSHOOT);
    let region_panels = panel_rects.map(|r| r.map(|(l, t, r, b)| (l - pad, t - pad, r + pad, b + pad)));

    // Region nur setzen, wenn sie sich ändert: SetWindowRgn zeichnet das ganze
    // Fenster neu – bei jedem Bild der Hover-Animation wäre das viel zu teuer.
    let shape = if hidden {
        RegionShape::Empty
    } else if expanded {
        RegionShape::Expanded {
            zone_top: size.height as i32 - px(MAGNIFY_ZONE),
            width: size.width as i32,
            height: size.height as i32,
            panels: region_panels,
        }
    } else {
        RegionShape::Bar { rect: (x - 2, y - 2, x + w + 2, y + h + 2), panels: region_panels }
    };
    let changed = LAST_REGION.lock().map(|mut last| last.insert(label, shape) != Some(shape)).unwrap_or(true);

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
    if hidden {
        crate::hyperglass::hide(glass_hwnd);
    } else {
        // Mit Hals zeichnet auch das Balken-Glas die verschmolzene Form (Fenster liegt bei x, y).
        let bar_neck = neck.as_ref().map(|n| crate::neck_glass::to_px(n, scale, (x, y)));
        crate::hyperglass::set_bar(glass_hwnd, dock_hwnd, w, h, scale, bar_neck);
    }
    // Echtes Glas hinter den offenen Panels (Kontrollzentrum, Mini-Player, Menüs, Vorschau).
    let to_px = |p: &BarRect| (px(p.x), px(p.y), px(p.x + p.width), px(p.y + p.height));
    let rects: Vec<_> = match &glass_rects {
        Some(list) => list.iter().map(to_px).collect(),
        None => panel_rects.iter().flatten().copied().collect(),
    };
    let size = (size.width as i32, size.height as i32);
    let panel_neck = neck.as_ref().map(|n| crate::neck_glass::to_px(n, scale, (0, 0)));
    if let Err(err) = crate::panel_glass::update(app, dock.label(), dock_hwnd, (pos.x, pos.y), size, &rects, panel_neck, scale, hidden) {
        log::error!("{err}");
    }
    Ok(())
}

/// Spielmodus an/aus für ein Dock. Das Dock-Fenster wird dabei NICHT versteckt (WebView2
/// zeichnet danach nicht mehr neu), sondern bekommt über `update_layout` eine leere Region.
pub fn set_visible(app: &AppHandle, label: &str, visible: bool) -> Result<(), String> {
    let dock = app.get_webview_window(label).ok_or_else(|| format!("Dock-Fenster {label} fehlt"))?;
    let glass = glass_window(app, &docks::glass_label(label))?;
    if visible {
        // Sicherheitsnetz: falls das Dock in der Zwischenzeit minimiert wurde.
        for window in [dock.as_ref().window(), glass.clone()] {
            if let Ok(handle) = window.hwnd() {
                crate::stay_visible::restore_if_minimized(HWND(handle.0));
            }
        }
    } else {
        glass.hide().map_err(|e| format!("Glas verstecken: {e}"))?;
    }
    let last = LAST_LAYOUT.lock().map_err(|_| "Layout gesperrt".to_string())?.get(label).cloned();
    match last {
        Some((bar, expanded, panels)) => update_layout(app, &dock, bar, expanded, panels, None, None),
        None => Ok(()), // Oberfläche hat noch kein Layout gemeldet
    }
}

/// Live-Miniaturen ins Dock-Fenster legen (Fenster-Vorschau).
pub fn show_thumbnails(dock: &WebviewWindow, rects: &[thumbnails::ThumbRect]) -> Result<(), String> {
    if docks::is_hidden(dock.label()) {
        return Ok(());
    }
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

fn glass_window(app: &AppHandle, label: &str) -> Result<Window, String> {
    app.get_window(label).ok_or_else(|| format!("Glas-Fenster {label} fehlt"))
}

/// Leitet Windows' AppBar-Nachrichten an `appbar.rs` weiter (nur das Haupt-Dock ist AppBar).
///
/// SAFETY: Muss im Thread aufgerufen werden, der das Fenster erzeugt hat.
pub unsafe fn forward_appbar_messages(hwnd: HWND) {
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
