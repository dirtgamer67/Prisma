//! Ein Glas-Fenster zeichnen: Rohbild weichzeichnen (`to_backdrop`), Form mit Randbrechung
//! rechnen (`render`) und ans Fenster geben (`layered`).

use std::collections::HashMap;

use windows::Win32::Foundation::RECT;
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{GetWindowRect, IsWindowVisible};

use super::render::{self, Backdrop, Look, Target};
use super::{capture, layered, Wanted};
use crate::win32;

pub fn to_backdrop(small: &capture::Small, origin: (i32, i32), blur: usize) -> Backdrop {
    let pixels = small.bgra.as_chunks::<4>().0.iter().map(|p| [f32::from(p[2]), f32::from(p[1]), f32::from(p[0])]).collect();
    let mut back = Backdrop {
        width: small.width,
        height: small.height,
        left: origin.0 as f32,
        top: origin.1 as f32,
        scale: small.scale,
        pixels,
    };
    back.blur(blur);
    back
}

pub type Area = (usize, usize, usize, usize);

/// Pro Glas: Zeichenfläche, zuletzt gezeichneter Bereich und Form.
pub type Surfaces = HashMap<isize, (layered::Surface, Option<Area>, Option<Wanted>)>;

/// `shape_only`: der Hintergrund ist derselbe wie beim letzten Mal, nur die Form hat sich
/// geändert – dann muss nur neu gezeichnet werden, was sich wirklich bewegt hat.
pub fn paint_window(raw: isize, wanted: &Wanted, back: &Backdrop, surfaces: &mut Surfaces, shape_only: bool) -> Result<(), String> {
    let hwnd = win32::from_raw(raw);
    let mut rect = RECT::default();
    // SAFETY: reine Abfragen an einem eigenen Fenster.
    let (visible, dpi) = unsafe {
        GetWindowRect(hwnd, &mut rect).map_err(|e| format!("Glas-Lage: {e}"))?;
        (IsWindowVisible(hwnd).as_bool(), GetDpiForWindow(hwnd))
    };
    let (width, height) = ((rect.right - rect.left).max(0) as usize, (rect.bottom - rect.top).max(0) as usize);
    if !visible || width == 0 || height == 0 {
        return Ok(());
    }
    let (mut surface, last, before) = match surfaces.remove(&raw) {
        Some(entry) if entry.0.width == width && entry.0.height == height => entry,
        _ => (layered::Surface::new(width, height)?, None, None),
    };
    // Mit Hals: auch dessen Bereich (samt Stück Balken) gehört zur Form.
    let mut rects = wanted.rects.clone();
    rects.extend(wanted.neck.as_ref().map(super::merge::bounds));
    let area = render::bounds(&rects, width, height);
    let neck_area = |w: &Wanted| w.neck.as_ref().and_then(|n| render::bounds(&[super::merge::bounds(n)], width, height));
    let dirty = match before {
        // Nur der Hals hat sich bewegt (z. B. Balken-Glas während der Blase): nur dort zeichnen,
        // wo er jetzt ist und wo er vorher war – nicht den ganzen Balken.
        Some(before) if shape_only && before.rects == wanted.rects && before.radius == wanted.radius => union(neck_area(wanted), neck_area(&before)),
        _ => union(area, last),
    };
    if let Some(dirty) = dirty {
        let scale = if dpi > 0 { dpi as f32 / 96.0 } else { 1.0 };
        let look = Look { band: 34.0 * scale, strength: 1.15, saturation: 1.4, chroma: 0.2 };
        let target = Target { origin: (rect.left, rect.top), width, height, rects: &wanted.rects, radius: wanted.radius, neck: wanted.neck.as_ref() };
        render::paint(back, &target, &look, surface.pixels(), dirty);
        surface.present(hwnd, dirty)?;
    }
    surfaces.insert(raw, (surface, area, Some(wanted.clone())));
    Ok(())
}

/// Bild eines (versteckten) Glases ganz durchsichtig machen und seine Zeichenfläche vergessen.
pub fn clear(raw: isize, surfaces: &mut Surfaces) -> Result<(), String> {
    let Some((mut surface, _, _)) = surfaces.remove(&raw) else { return Ok(()) };
    surface.pixels().fill(0);
    let (width, height) = (surface.width, surface.height);
    surface.present(win32::from_raw(raw), (0, 0, width, height))
}

fn union(a: Option<Area>, b: Option<Area>) -> Option<Area> {
    match (a, b) {
        (Some(a), Some(b)) => Some((a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))),
        (one, other) => one.or(other),
    }
}
