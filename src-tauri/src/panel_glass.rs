//! Echtes Glas hinter den Panels über dem Dock (Kontrollzentrum, Mini-Player, Menüs,
//! Fenster-Vorschau, Tray-Überlauf).
//!
//! Die Panels liegen im durchsichtigen Dock-Fenster – CSS kann den Desktop dahinter nicht
//! weichzeichnen. Deshalb hat jedes Dock ein zweites Glas-Fenster ohne Inhalt ("pglass",
//! "pglass-1" …): so groß wie das Dock-Fenster, direkt dahinter, und seine Fensterregion
//! schneidet genau die abgerundeten Panels aus. Ohne offenes Panel ist es versteckt.

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering};
use std::sync::{LazyLock, Mutex};

use tauri::{AppHandle, Manager};
use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{CombineRgn, CreateRectRgn, CreateRoundRectRgn, DeleteObject, SetWindowRgn, HRGN, RGN_OR};
use windows::Win32::UI::WindowsAndMessaging::{SetWindowPos, ShowWindow, SWP_NOACTIVATE, SWP_SHOWWINDOW, SW_HIDE};

use crate::theme::Theme;

/// Panel-Rechteck in Fenster-Pixeln: links, oben, rechts, unten.
pub type PxRect = (i32, i32, i32, i32);

/// Panel-Glas an (Theme-Schalter „Panels“, Unschärfe > 0, Transparenz nicht reduziert)?
static ENABLED: AtomicBool = AtomicBool::new(true);
/// Eckenradius der Panels in logischen Pixeln (als f32-Bits).
static RADIUS: AtomicU32 = AtomicU32::new(0x4190_0000); // 18.0
/// Zuletzt gesetzte Form pro Panel-Glas – SetWindowRgn nur bei Änderungen.
static SHAPES: LazyLock<Mutex<HashMap<String, Shape>>> = LazyLock::new(Default::default);

#[derive(Debug, Clone, PartialEq)]
struct Shape {
    origin: (i32, i32),
    size: (i32, i32),
    /// Eckenradius in physischen Pixeln.
    radius: i32,
    rects: Vec<PxRect>,
    /// Hals zum Balken (nur echtes Glas, nur während der Blasen-Animation) und seine Fläche.
    neck: Option<(crate::hyperglass::merge::Neck, PxRect)>,
}

/// "main" → "pglass", "dock-3" → "pglass-3"
pub fn label_for(dock: &str) -> String {
    match dock.strip_prefix("dock-") {
        Some(number) => format!("pglass-{number}"),
        None => "pglass".into(),
    }
}

/// Theme geändert (und beim Start): an/aus und Eckenradius merken.
pub fn configure(theme: &Theme) {
    ENABLED.store(theme.panel_glass(), Ordering::Relaxed);
    RADIUS.store((theme.corners.panel_radius() as f32).to_bits(), Ordering::Relaxed);
}

/// Panel-Glas zu einem Dock anlegen (unsichtbar, klickdurchlässig, Acrylic wie der Balken).
pub fn create(app: &AppHandle, dock: &str) -> Result<(), String> {
    configure(&crate::state::lock(&app.state::<crate::state::AppState>().settings, "Einstellungen").theme);
    crate::dock_glass::create(app, &label_for(dock))
}

/// Dock entfernt (Bildschirm abgesteckt): Glas schließen und Form vergessen.
pub fn destroy(app: &AppHandle, dock: &str) {
    let label = label_for(dock);
    if let Ok(mut shapes) = SHAPES.lock() {
        shapes.remove(&label);
    }
    if let Some(window) = app.get_window(&label)
        && let Err(err) = window.destroy()
    {
        log::error!("Panel-Glas {label} schließen: {err}");
    }
}

/// Nach jeder Layout-Meldung eines Docks: Glas hinter die offenen Panels legen oder verstecken.
/// `origin`/`size`: Dock-Fenster auf dem Bildschirm; `rects`: Panels in Fenster-Pixeln.
#[allow(clippy::too_many_arguments)]
/// `neck`: Hals zum Balken in Fenster-Pixeln – nur das echte Glas zeichnet ihn (Acrylic kennt nur
/// die Fensterregion, ein Rechteck dort sähe man).
pub fn update(
    app: &AppHandle,
    dock: &str,
    dock_hwnd: HWND,
    origin: (i32, i32),
    size: (i32, i32),
    rects: &[PxRect],
    neck: Option<crate::hyperglass::merge::Neck>,
    scale: f64,
    hidden: bool,
) -> Result<(), String> {
    let label = label_for(dock);
    let window = app.get_window(&label).ok_or_else(|| format!("Panel-Glas {label} fehlt"))?;
    let hwnd = HWND(window.hwnd().map_err(|e| format!("Panel-Glas-Handle: {e}"))?.0); // Tauri nutzt eine ältere windows-Crate
    let mut radius = (f64::from(f32::from_bits(RADIUS.load(Ordering::Relaxed))) * scale).round() as i32;
    let neck = neck.filter(|_| crate::hyperglass::is_real(hwnd)).and_then(|n| crate::neck_glass::panel_area(&n).map(|area| (n, area)));
    // Mit Hals: Ecken wie die sichtbare Blase (ihr Radius ändert sich beim Morph); das Panel
    // selbst sind dann die eigenen Rechtecke – der Hals verschmilzt nur noch mit dem Balken.
    let neck = neck.map(|(mut n, area)| {
        if let Some((_, r)) = n.panel.take() {
            radius = r.round() as i32;
        }
        (n, area)
    });
    let mut wanted = wanted_shape(ENABLED.load(Ordering::Relaxed) && !hidden, origin, size, radius, rects);
    if let Some(shape) = wanted.as_mut() {
        shape.neck = neck;
    }

    let mut shapes = SHAPES.lock().map_err(|_| "Panel-Glas gesperrt".to_string())?;
    if shapes.get(&label) == wanted.as_ref() {
        return Ok(()); // nichts geändert (auch: weiterhin versteckt)
    }
    match wanted {
        None => {
            // SAFETY: eigenes Fenster; der Rückgabewert sagt nur, ob es vorher sichtbar war.
            let _ = unsafe { ShowWindow(hwnd, SW_HIDE) };
            crate::hyperglass::hide(hwnd);
            shapes.remove(&label);
        }
        Some(shape) => {
            // SAFETY: eigene Fenster; die Region gehört nach SetWindowRgn Windows.
            unsafe {
                if SetWindowRgn(hwnd, Some(region(&shape)), true) == 0 {
                    return Err("Panel-Glas: SetWindowRgn fehlgeschlagen".into());
                }
                SetWindowPos(hwnd, Some(dock_hwnd), shape.origin.0, shape.origin.1, shape.size.0, shape.size.1, SWP_NOACTIVATE | SWP_SHOWWINDOW)
                    .map_err(|e| format!("Panel-Glas positionieren: {e}"))?;
            }
            crate::hyperglass::set_shape_with_neck(hwnd, dock_hwnd, &shape.rects, shape.radius as f32, shape.neck.map(|(n, _)| n));
            shapes.insert(label, shape);
        }
    }
    Ok(())
}

/// Welche Form das Glas haben soll; `None` = verstecken (aus, Spielmodus oder kein Panel offen).
fn wanted_shape(visible: bool, origin: (i32, i32), size: (i32, i32), radius: i32, rects: &[PxRect]) -> Option<Shape> {
    let rects: Vec<PxRect> = rects.iter().copied().filter(|(l, t, r, b)| r > l && b > t).collect();
    (visible && !rects.is_empty()).then(|| Shape { origin, size, radius: radius.max(0), rects, neck: None })
}

/// Vereinigung abgerundeter Rechtecke. Gehört danach dem Fenster (SetWindowRgn).
fn region(shape: &Shape) -> HRGN {
    let diameter = shape.radius * 2;
    // SAFETY: nur Regionen erzeugen/verknüpfen; die Hilfs-Regionen werden freigegeben.
    unsafe {
        let total = CreateRectRgn(0, 0, 0, 0);
        for &(l, t, r, b) in &shape.rects {
            // CreateRoundRectRgn schließt rechts/unten aus – deshalb +1.
            let part = if diameter > 0 { CreateRoundRectRgn(l, t, r + 1, b + 1, diameter, diameter) } else { CreateRectRgn(l, t, r, b) };
            CombineRgn(Some(total), Some(total), Some(part), RGN_OR);
            let _ = DeleteObject(part.into());
        }
        // Der Hals: ein schlichtes Rechteck genügt – das echte Glas macht außerhalb der Form
        // jeden Bildpunkt durchsichtig.
        if let Some((_, (l, t, r, b))) = shape.neck {
            let part = CreateRectRgn(l, t, r, b);
            CombineRgn(Some(total), Some(total), Some(part), RGN_OR);
            let _ = DeleteObject(part.into());
        }
        total
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn namen_der_panel_glaeser() {
        assert_eq!(label_for("main"), "pglass");
        assert_eq!(label_for("dock-2"), "pglass-2");
    }

    #[test]
    fn versteckt_ohne_panel_oder_im_spielmodus() {
        let panel = [(10, 10, 110, 60)];
        assert!(wanted_shape(true, (0, 0), (800, 400), 18, &[]).is_none());
        assert!(wanted_shape(false, (0, 0), (800, 400), 18, &panel).is_none());
        // leere Rechtecke (Panel noch ohne Größe) zählen nicht
        assert!(wanted_shape(true, (0, 0), (800, 400), 18, &[(5, 5, 5, 40)]).is_none());
        let shape = wanted_shape(true, (0, 0), (800, 400), -3, &panel).expect("sichtbar");
        assert_eq!((shape.rects.len(), shape.radius), (1, 0));
    }

    #[test]
    fn startwert_des_radius_ist_18() {
        assert_eq!(f32::from_bits(RADIUS.load(Ordering::Relaxed)), 18.0);
    }
}
