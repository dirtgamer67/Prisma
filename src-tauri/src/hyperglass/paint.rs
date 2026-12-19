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

pub fn paint_window(raw: isize, wanted: &Wanted, back: &Backdrop, surfaces: &mut HashMap<isize, (layered::Surface, Option<Area>)>) -> Result<(), String> {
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
    let (mut surface, last) = match surfaces.remove(&raw) {
        Some(entry) if entry.0.width == width && entry.0.height == height => entry,
        _ => (layered::Surface::new(width, height)?, None),
    };
    // Mit Hals: auch dessen Bereich (samt Stück Balken) gehört zur Form.
    let mut rects = wanted.rects.clone();
    rects.extend(wanted.neck.as_ref().map(super::merge::bounds));
    let area = render::bounds(&rects, width, height);
    let dirty = match (area, last) {
        (Some(a), Some(b)) => Some((a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))),
        (one, other) => one.or(other),
    };
    if let Some(dirty) = dirty {
        let scale = if dpi > 0 { dpi as f32 / 96.0 } else { 1.0 };
        let look = Look { band: 34.0 * scale, strength: 1.15, saturation: 1.4, chroma: 0.2 };
        let target = Target { origin: (rect.left, rect.top), width, height, rects: &wanted.rects, radius: wanted.radius, neck: wanted.neck.as_ref() };
        render::paint(back, &target, &look, surface.pixels(), dirty);
        surface.present(hwnd, dirty)?;
    }
    surfaces.insert(raw, (surface, area));
    Ok(())
}
