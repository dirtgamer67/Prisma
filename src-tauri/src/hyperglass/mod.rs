//! Echtes Glas (wie „HyperGlass“ in RustyFiles): Statt Windows-Acrylic zeichnet Prisma das Glas
//! hinter Dock, Panels, Suche und Startmenü selbst – aus dem Bildschirmbild dahinter,
//! weichgezeichnet, mit Lichtbrechung am Rand.
//!
//! Ablauf: `capture` liefert bei jeder Bildschirmänderung ein auf 1/8 verkleinertes Bild,
//! der Thread `hyperglass` zeichnet daraus jedes sichtbare Glas-Fenster neu (`render`,
//! `layered`). Glas-Fenster melden ihre Form über `set_shape`/`hide`. Nur auf dem
//! Hauptbildschirm; andere Bildschirme behalten Acrylic.

mod capture;
mod layered;
mod render;

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, LazyLock, Mutex};
use std::time::Duration;

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromPoint, MONITORINFO, MONITOR_DEFAULTTOPRIMARY};
use windows::Win32::UI::HiDpi::GetDpiForWindow;
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, GetWindowRect, IsWindowVisible, SetWindowDisplayAffinity, SetWindowLongPtrW, GWL_EXSTYLE, WDA_EXCLUDEFROMCAPTURE,
    WS_EX_LAYERED, WS_EX_NOREDIRECTIONBITMAP,
};

pub use render::PxRect;
use render::{Backdrop, Look, Target};

use crate::theme::Theme;
use crate::win32;

/// Gläser auf dem Hauptbildschirm, die selbst gezeichnet werden.
const LABELS: [&str; 4] = ["glass", "pglass", "search-glass", "start-glass"];
/// Bilder pro Sekunde: ruhig 30, während sich Glas bewegt 60.
const IDLE_GAP_MS: u64 = 33;
const MOVING_GAP_MS: u64 = 16;

static ACTIVE: AtomicBool = AtomicBool::new(false);
/// Eckenradius des Balkens in logischen Pixeln (als f32-Bits), aus dem Theme.
static BAR_RADIUS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x4100_0000); // 8.0
static GAP_MS: LazyLock<Arc<AtomicU64>> = LazyLock::new(|| Arc::new(AtomicU64::new(IDLE_GAP_MS)));
static SHARED: LazyLock<(Mutex<Shared>, Condvar)> = LazyLock::new(Default::default);
/// Die Aufnahme muss leben, solange Prisma läuft.
static CAPTURE: Mutex<Option<CaptureHandle>> = Mutex::new(None);

struct CaptureHandle(#[allow(dead_code)] capture::Capture);
// SAFETY: Die Aufnahme-Objekte sind WinRT-„agile“ Objekte; sie werden nur gehalten und am Ende verworfen.
unsafe impl Send for CaptureHandle {}

#[derive(Default)]
struct Shared {
    /// Neues kleines Bild + Bildschirm-Ursprung, noch nicht verarbeitet.
    small: Option<(capture::Small, (i32, i32))>,
    windows: HashMap<isize, Wanted>,
    /// Fenster, die per `prepare` fürs selbst gezeichnete Glas eingerichtet sind (die anderen
    /// haben Acrylic + feste Durchsichtigkeit – UpdateLayeredWindow lehnt sie ab).
    prepared: std::collections::HashSet<isize>,
    /// Prisma-Fenster vor dem Glas, schon aus der Aufnahme genommen.
    excluded: std::collections::HashSet<isize>,
    dirty: bool,
    /// Weichzeichner-Radius im kleinen Bild.
    blur: usize,
}

#[derive(Clone)]
struct Wanted {
    rects: Vec<PxRect>,
    radius: f32,
}

/// Beim Start: Aufnahme des Hauptbildschirms und Zeichen-Thread starten. Klappt das nicht
/// (ältere Windows-Version, keine Grafikkarte), bleibt alles bei Acrylic.
pub fn start(theme: &Theme) {
    configure(theme);
    // SAFETY: reine Abfragen; `info` ist lokal und hat die richtige Größe.
    let (monitor, origin) = unsafe {
        let monitor = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
        let _ = GetMonitorInfoW(monitor, &mut info);
        (monitor, (info.rcMonitor.left, info.rcMonitor.top))
    };
    let on_frame = move |small| {
        let (lock, wake) = &*SHARED;
        if let Ok(mut shared) = lock.lock() {
            shared.small = Some((small, origin));
            shared.dirty = true;
            wake.notify_one();
        }
    };
    match capture::start(monitor, GAP_MS.clone(), on_frame) {
        Ok(capture) => {
            if let Ok(mut slot) = CAPTURE.lock() {
                *slot = Some(CaptureHandle(capture));
            }
            if let Err(err) = std::thread::Builder::new().name("hyperglass".into()).spawn(render_loop) {
                log::error!("Glas-Thread: {err}");
                return;
            }
            ACTIVE.store(true, Ordering::Relaxed);
            log::info!("Echtes Glas aktiv (Bildschirm wird mitgelesen)");
        }
        Err(err) => log::error!("Echtes Glas nicht verfügbar, bleibe bei Acrylic: {err}"),
    }
}

/// Zeichnet Prisma dieses Glas selbst?
pub fn handles(label: &str) -> bool {
    ACTIVE.load(Ordering::Relaxed) && LABELS.contains(&label)
}

/// Glas-Fenster vorbereiten: aus der Aufnahme nehmen (sonst sähe es sich selbst) und als
/// Layered-Fenster frisch setzen (vorher gesetzte Durchsichtigkeit stört UpdateLayeredWindow).
/// Nur beim ersten Mal: Wer das Layered-Bit später nochmal aus- und einschaltet, während der
/// Zeichen-Thread gerade malt, bekommt „Falscher Parameter“ (Startmenü ruft das pro Bild auf).
pub fn prepare(hwnd: HWND) {
    let first = SHARED.0.lock().map(|shared| !shared.prepared.contains(&win32::to_raw(hwnd))).unwrap_or(false);
    if !first {
        return;
    }
    // SAFETY: eigenes Fenster; nur Stil-Bits und Anzeige-Eigenschaft.
    unsafe {
        // Durchsichtige Tauri-Fenster haben keine Umleitungs-Bitmap (WS_EX_NOREDIRECTIONBITMAP) –
        // damit lehnt UpdateLayeredWindow jedes Bild ab.
        let style = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) & !(WS_EX_NOREDIRECTIONBITMAP.0 as isize);
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style & !(WS_EX_LAYERED.0 as isize));
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, style | WS_EX_LAYERED.0 as isize);
        if let Err(err) = SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE) {
            log::error!("Glas aus der Aufnahme nehmen: {err}");
        }
    }
    if let Ok(mut shared) = SHARED.0.lock() {
        shared.prepared.insert(win32::to_raw(hwnd));
        shared.dirty = true;
    }
    SHARED.1.notify_one();
}

/// Theme: Stärke des Weichzeichners (Regler „Unschärfe“).
pub fn configure(theme: &Theme) {
    BAR_RADIUS.store((theme.corners.bar_radius() as f32).to_bits(), Ordering::Relaxed);
    if let Ok(mut shared) = SHARED.0.lock() {
        shared.blur = 1 + (theme.blur.clamp(0.0, 1.0) * 4.0).round() as usize;
        shared.dirty = true;
    }
    SHARED.1.notify_one();
}

/// Form eines Glas-Fensters (Rechtecke in Fenster-Pixeln, Eckenradius in Pixeln).
/// `content`: das Prisma-Fenster vor dem Glas (Dock, Suche, Startmenü). Es wird ebenfalls aus
/// der Aufnahme genommen – sonst stünden seine Icons verschwommen im eigenen Glas.
pub fn set_shape(hwnd: HWND, content: HWND, rects: &[PxRect], radius: f32) {
    if !ACTIVE.load(Ordering::Relaxed) {
        return;
    }
    GAP_MS.store(MOVING_GAP_MS, Ordering::Relaxed);
    let (lock, wake) = &*SHARED;
    if let Ok(mut shared) = lock.lock() {
        if !shared.prepared.contains(&win32::to_raw(hwnd)) {
            return; // Acrylic-Glas (z. B. auf einem Neben-Bildschirm)
        }
        if shared.excluded.insert(win32::to_raw(content)) {
            // SAFETY: eigenes Fenster; ändert nur, ob es in Bildschirmaufnahmen erscheint.
            if let Err(err) = unsafe { SetWindowDisplayAffinity(content, WDA_EXCLUDEFROMCAPTURE) } {
                log::error!("Prisma-Fenster aus der Aufnahme nehmen: {err}");
            }
        }
        shared.windows.insert(win32::to_raw(hwnd), Wanted { rects: rects.to_vec(), radius });
        shared.dirty = true;
        wake.notify_one();
    }
}

/// Glas unter dem Dock-Balken: ganzes Fenster, Ecken wie der Balken.
pub fn set_bar(hwnd: HWND, dock: HWND, width: i32, height: i32, scale: f64) {
    let radius = f32::from_bits(BAR_RADIUS.load(Ordering::Relaxed)) * scale as f32;
    set_shape(hwnd, dock, &[(0, 0, width, height)], radius);
}

/// Glas-Fenster versteckt: nicht mehr zeichnen.
pub fn hide(hwnd: HWND) {
    if let Ok(mut shared) = SHARED.0.lock() {
        shared.windows.remove(&win32::to_raw(hwnd));
    }
}

fn render_loop() {
    let mut surfaces: HashMap<isize, (layered::Surface, Option<Area>)> = HashMap::new();
    let mut backdrop: Option<Backdrop> = None;
    loop {
        let (small, windows, blur) = {
            let (lock, wake) = &*SHARED;
            let Ok(mut shared) = lock.lock() else { return };
            while !shared.dirty {
                let Ok((guard, timeout)) = wake.wait_timeout(shared, Duration::from_millis(500)) else { return };
                shared = guard;
                if timeout.timed_out() {
                    GAP_MS.store(IDLE_GAP_MS, Ordering::Relaxed); // nichts bewegt sich mehr
                }
            }
            shared.dirty = false;
            (shared.small.take(), shared.windows.clone(), shared.blur)
        };
        if let Some((small, origin)) = small {
            backdrop = Some(to_backdrop(small, origin, blur));
        }
        let Some(back) = &backdrop else { continue };
        for (raw, wanted) in &windows {
            if let Err(err) = paint_window(*raw, wanted, back, &mut surfaces) {
                log::error!("Glas zeichnen: {err}");
            }
        }
        surfaces.retain(|raw, _| windows.contains_key(raw));
    }
}

fn to_backdrop(small: capture::Small, origin: (i32, i32), blur: usize) -> Backdrop {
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

type Area = (usize, usize, usize, usize);

fn paint_window(raw: isize, wanted: &Wanted, back: &Backdrop, surfaces: &mut HashMap<isize, (layered::Surface, Option<Area>)>) -> Result<(), String> {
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
    let area = render::bounds(&wanted.rects, width, height);
    let dirty = match (area, last) {
        (Some(a), Some(b)) => Some((a.0.min(b.0), a.1.min(b.1), a.2.max(b.2), a.3.max(b.3))),
        (one, other) => one.or(other),
    };
    if let Some(dirty) = dirty {
        let scale = if dpi > 0 { dpi as f32 / 96.0 } else { 1.0 };
        let look = Look { band: 22.0 * scale, strength: 0.75, saturation: 1.35 };
        let target = Target { origin: (rect.left, rect.top), width, height, rects: &wanted.rects, radius: wanted.radius };
        render::paint(back, &target, &look, surface.pixels(), dirty);
        surface.present(hwnd, dirty)?;
    }
    surfaces.insert(raw, (surface, area));
    Ok(())
}
