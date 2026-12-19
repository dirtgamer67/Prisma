//! Echtes Glas (wie „HyperGlass“ in RustyFiles): Statt Windows-Acrylic zeichnet Prisma das Glas
//! hinter Dock, Panels, Suche und Startmenü selbst – aus dem Bildschirmbild dahinter,
//! weichgezeichnet, mit Lichtbrechung am Rand.
//!
//! Ablauf: `capture` liefert bei jeder Bildschirmänderung ein auf 1/8 verkleinertes Bild,
//! der Thread `hyperglass` zeichnet daraus jedes sichtbare Glas-Fenster neu (`render`,
//! `layered`). Glas-Fenster melden ihre Form über `set_shape`/`hide`. Jeder Bildschirm hat
//! seine eigene Aufnahme (`screens`); ein Glas nimmt das Bild des Bildschirms, auf dem es liegt.

mod capture;
mod layered;
pub mod merge;
mod paint;
mod render;
mod screens;

use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Arc, Condvar, LazyLock, Mutex};
use std::time::Duration;

use windows::Win32::Foundation::HWND;
use windows::Win32::Graphics::Gdi::{MonitorFromWindow, MONITOR_DEFAULTTONEAREST};
use windows::Win32::UI::WindowsAndMessaging::{
    GetWindowLongPtrW, IsWindow, SetWindowDisplayAffinity, SetWindowLongPtrW, GWL_EXSTYLE, WDA_EXCLUDEFROMCAPTURE,
    WS_EX_LAYERED, WS_EX_NOREDIRECTIONBITMAP,
};

pub use render::PxRect;
use render::Backdrop;

use crate::theme::Theme;
use crate::win32;

/// Gläser, die selbst gezeichnet werden: Balken und Panels jedes Docks (`glass`, `glass-N`,
/// `pglass`, `pglass-N`), Suche und Startmenü.
fn is_glass_label(label: &str) -> bool {
    let base = label.split_once('-').map_or(label, |(base, rest)| if rest.parse::<usize>().is_ok() { base } else { label });
    matches!(base, "glass" | "pglass" | "search-glass" | "start-glass")
}
/// Bilder pro Sekunde: ruhig 15 (weichgezeichneter Hintergrund – mehr sieht man nicht, kostet
/// aber bei bewegtem Hintergrund auf drei Bildschirmen das Doppelte), während sich Glas bewegt 60.
const IDLE_GAP_MS: u64 = 66;
const MOVING_GAP_MS: u64 = 16;

static ACTIVE: AtomicBool = AtomicBool::new(false);
/// Eckenradius des Balkens in logischen Pixeln (als f32-Bits), aus dem Theme.
static BAR_RADIUS: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0x4100_0000); // 8.0
static GAP_MS: LazyLock<Arc<AtomicU64>> = LazyLock::new(|| Arc::new(AtomicU64::new(IDLE_GAP_MS)));
static SHARED: LazyLock<(Mutex<Shared>, Condvar)> = LazyLock::new(Default::default);

#[derive(Default)]
struct Shared {
    /// Neue kleine Bilder pro Bildschirm (+ Bildschirm-Ursprung), noch nicht verarbeitet.
    frames: HashMap<isize, (capture::Small, (i32, i32))>,
    windows: HashMap<isize, Wanted>,
    /// Gerade versteckte Gläser: ihr Bild wird geleert (siehe `hide`).
    cleared: Vec<isize>,
    /// Fenster, die per `prepare` fürs selbst gezeichnete Glas eingerichtet sind (die anderen
    /// haben Acrylic + feste Durchsichtigkeit – UpdateLayeredWindow lehnt sie ab).
    prepared: std::collections::HashSet<isize>,
    /// Prisma-Fenster vor dem Glas, schon aus der Aufnahme genommen.
    excluded: std::collections::HashSet<isize>,
    dirty: bool,
    /// Gläser, deren Form sich seit dem letzten Zeichnen geändert hat.
    reshaped: std::collections::HashSet<isize>,
    /// Alle Gläser neu zeichnen (Theme geändert, Glas frisch vorbereitet).
    repaint_all: bool,
    /// Wann sich zuletzt eine Glas-Form geändert hat (für den Takt der Aufnahmen).
    last_shape: Option<std::time::Instant>,
    /// Weichzeichner-Radius im kleinen Bild.
    blur: usize,
}

#[derive(Clone)]
pub(super) struct Wanted {
    pub(super) rects: Vec<PxRect>,
    pub(super) radius: f32,
    pub(super) neck: Option<merge::Neck>,
}

/// Beim Start: Aufnahmen aller Bildschirme und Zeichen-Thread starten. Klappt das nicht
/// (ältere Windows-Version, keine Grafikkarte), bleibt alles bei Acrylic.
pub fn start(theme: &Theme) {
    configure(theme);
    let running = screens::sync();
    if running == 0 {
        log::error!("Echtes Glas nicht verfügbar, bleibe bei Acrylic");
        return;
    }
    if let Err(err) = std::thread::Builder::new().name("hyperglass".into()).spawn(render_loop) {
        log::error!("Glas-Thread: {err}");
        return;
    }
    ACTIVE.store(true, Ordering::Relaxed);
    log::info!("Echtes Glas aktiv ({running} Bildschirm(e) werden mitgelesen)");
}

/// Bildschirme an- oder abgesteckt: Aufnahmen anpassen.
pub fn sync_monitors() {
    if ACTIVE.load(Ordering::Relaxed) {
        let running = screens::sync();
        log::info!("Echtes Glas: {running} Bildschirm(e) werden mitgelesen");
    }
}

/// Neues Bild eines Bildschirms (aus `screens`, Thread der Aufnahme).
fn frame_arrived(monitor: isize, small: capture::Small, origin: (i32, i32)) {
    let (lock, wake) = &*SHARED;
    if let Ok(mut shared) = lock.lock() {
        shared.frames.insert(monitor, (small, origin));
        shared.dirty = true;
        wake.notify_one();
    }
}

/// Mindestabstand zwischen zwei verarbeiteten Bildern (gilt für alle Aufnahmen).
fn gap_ms() -> Arc<AtomicU64> {
    GAP_MS.clone()
}

/// Zeichnet Prisma dieses Glas selbst?
pub fn handles(label: &str) -> bool {
    ACTIVE.load(Ordering::Relaxed) && is_glass_label(label)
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
        if std::env::var_os("PRISMA_DEBUG_CAPTURE").is_none() && let Err(err) = SetWindowDisplayAffinity(hwnd, WDA_EXCLUDEFROMCAPTURE) {
            log::error!("Glas aus der Aufnahme nehmen: {err}");
        }
    }
    if let Ok(mut shared) = SHARED.0.lock() {
        shared.prepared.insert(win32::to_raw(hwnd));
        shared.repaint_all = true;
        shared.dirty = true;
    }
    SHARED.1.notify_one();
}

/// Theme: Stärke des Weichzeichners (Regler „Unschärfe“).
pub fn configure(theme: &Theme) {
    BAR_RADIUS.store((theme.corners.bar_radius() as f32).to_bits(), Ordering::Relaxed);
    if let Ok(mut shared) = SHARED.0.lock() {
        shared.blur = 1 + (theme.blur.clamp(0.0, 1.0) * 4.0).round() as usize;
        shared.repaint_all = true;
        shared.dirty = true;
    }
    SHARED.1.notify_one();
}

/// Form eines Glas-Fensters (Rechtecke in Fenster-Pixeln, Eckenradius in Pixeln).
/// `content`: das Prisma-Fenster vor dem Glas (Dock, Suche, Startmenü). Es wird ebenfalls aus
/// der Aufnahme genommen – sonst stünden seine Icons verschwommen im eigenen Glas.
pub fn set_shape(hwnd: HWND, content: HWND, rects: &[PxRect], radius: f32) {
    set_shape_with_neck(hwnd, content, rects, radius, None);
}

/// Wie `set_shape`, dazu der Hals zum Dock-Balken (Panel-Glas während der Blasen-Animation).
pub fn set_shape_with_neck(hwnd: HWND, content: HWND, rects: &[PxRect], radius: f32, neck: Option<merge::Neck>) {
    if !ACTIVE.load(Ordering::Relaxed) {
        return;
    }
    GAP_MS.store(MOVING_GAP_MS, Ordering::Relaxed);
    let (lock, wake) = &*SHARED;
    if let Ok(mut shared) = lock.lock() {
        if !shared.prepared.contains(&win32::to_raw(hwnd)) {
            return; // Acrylic-Glas (echtes Glas aus oder Fenster noch nicht vorbereitet)
        }
        if shared.excluded.insert(win32::to_raw(content)) && std::env::var_os("PRISMA_DEBUG_CAPTURE").is_none() {
            // SAFETY: eigenes Fenster; ändert nur, ob es in Bildschirmaufnahmen erscheint.
            if let Err(err) = unsafe { SetWindowDisplayAffinity(content, WDA_EXCLUDEFROMCAPTURE) } {
                log::error!("Prisma-Fenster aus der Aufnahme nehmen: {err}");
            }
        }
        shared.windows.insert(win32::to_raw(hwnd), Wanted { rects: rects.to_vec(), radius, neck });
        shared.reshaped.insert(win32::to_raw(hwnd));
        shared.last_shape = Some(std::time::Instant::now());
        shared.dirty = true;
        wake.notify_one();
    }
}

/// Glas unter dem Dock-Balken: ganzes Fenster, Ecken wie der Balken.
/// `neck`: Hals zum Panel in Fenster-Pixeln dieses Glases (nur während der Blasen-Animation).
pub fn set_bar(hwnd: HWND, dock: HWND, width: i32, height: i32, scale: f64, neck: Option<merge::Neck>) {
    let radius = f32::from_bits(BAR_RADIUS.load(Ordering::Relaxed)) * scale as f32;
    set_shape_with_neck(hwnd, dock, &[(0, 0, width, height)], radius, neck);
}

/// Zeichnet Prisma dieses Glas-Fenster selbst (sonst Acrylic)?
pub fn is_real(hwnd: HWND) -> bool {
    ACTIVE.load(Ordering::Relaxed) && SHARED.0.lock().map(|shared| shared.prepared.contains(&win32::to_raw(hwnd))).unwrap_or(false)
}

/// Glas-Fenster versteckt: nicht mehr zeichnen.
/// Ein verstecktes Layered-Fenster behält sein letztes Bild – beim nächsten Zeigen stünde für ein,
/// zwei Bilder das alte (volle) Glas da, bevor die neue Form gezeichnet ist. Darum wird es geleert.
pub fn hide(hwnd: HWND) {
    if let Ok(mut shared) = SHARED.0.lock() {
        let raw = win32::to_raw(hwnd);
        if shared.windows.remove(&raw).is_some() {
            shared.cleared.push(raw);
            shared.dirty = true;
            SHARED.1.notify_one();
        }
    }
}

fn render_loop() {
    let mut surfaces = paint::Surfaces::new();
    // Pro Bildschirm: weichgezeichnetes Bild + mit welcher Unschärfe es gerechnet wurde.
    let mut backdrops: HashMap<isize, (Backdrop, usize)> = HashMap::new();
    // Letztes Rohbild jedes Bildschirms (für neues Weichzeichnen nach Theme-Änderung).
    let mut raw: HashMap<isize, (capture::Small, (i32, i32))> = HashMap::new();
    loop {
        let (frames, windows, reshaped, repaint_all, blur, cleared) = {
            let (lock, wake) = &*SHARED;
            let Ok(mut shared) = lock.lock() else { return };
            while !shared.dirty {
                let Ok((guard, _)) = wake.wait_timeout(shared, Duration::from_millis(500)) else { return };
                shared = guard;
            }
            // Ruhig, sobald sich 0,5 s keine Glas-Form geändert hat. (Nicht am Warten erkennbar:
            // ein bewegter Hintergrund liefert ständig Bilder.)
            let moving = shared.last_shape.is_some_and(|at| at.elapsed() < Duration::from_millis(500));
            GAP_MS.store(if moving { MOVING_GAP_MS } else { IDLE_GAP_MS }, Ordering::Relaxed);
            shared.dirty = false;
            (
                std::mem::take(&mut shared.frames),
                shared.windows.clone(),
                std::mem::take(&mut shared.reshaped),
                std::mem::take(&mut shared.repaint_all),
                shared.blur,
                std::mem::take(&mut shared.cleared),
            )
        };
        // Versteckte Gläser leeren – außer sie sind inzwischen schon wieder offen.
        for raw_hwnd in cleared.iter().filter(|raw_hwnd| !windows.contains_key(raw_hwnd)) {
            if let Err(err) = paint::clear(*raw_hwnd, &mut surfaces) {
                log::error!("Glas leeren: {err}");
            }
        }
        let fresh: std::collections::HashSet<isize> = frames.keys().copied().collect();
        let mut rebuilt = std::collections::HashSet::new();
        raw.extend(frames);
        for (raw_hwnd, wanted) in &windows {
            let hwnd = win32::from_raw(*raw_hwnd);
            // SAFETY: reine Abfragen; ein ungültiges Handle liefert nur false bzw. den nächsten Bildschirm.
            let (alive, monitor) = unsafe { (IsWindow(Some(hwnd)).as_bool(), MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST).0 as isize) };
            if !alive {
                hide(hwnd); // Fenster geschlossen (Bildschirm abgesteckt)
                continue;
            }
            // Nur neu zeichnen, was sich geändert hat: neues Bild dieses Bildschirms, neue Form,
            // neues Theme. Sonst zeichnete jedes Bild eines Bildschirms die Gläser aller neu.
            let stale_blur = backdrops.get(&monitor).is_some_and(|(_, used)| *used != blur);
            if !(fresh.contains(&monitor) || reshaped.contains(raw_hwnd) || repaint_all || stale_blur || !backdrops.contains_key(&monitor)) {
                continue;
            }
            // Rohbild erst jetzt weichzeichnen – nur für Bildschirme, auf denen Glas zu sehen ist,
            // und pro Durchgang nur einmal (mehrere Gläser auf einem Bildschirm).
            let needs_backdrop = fresh.contains(&monitor) || stale_blur || !backdrops.contains_key(&monitor);
            if needs_backdrop && rebuilt.insert(monitor)
                && let Some((small, origin)) = raw.get(&monitor)
            {
                backdrops.insert(monitor, (paint::to_backdrop(small, *origin, blur), blur));
            }
            let Some((back, _)) = backdrops.get(&monitor) else { continue };
            let shape_only = !(fresh.contains(&monitor) || repaint_all || stale_blur || needs_backdrop);
            if let Err(err) = paint::paint_window(*raw_hwnd, wanted, back, &mut surfaces, shape_only) {
                log::error!("Glas zeichnen: {err}");
            }
        }
        surfaces.retain(|raw_hwnd, _| windows.contains_key(raw_hwnd));
    }
}

#[cfg(test)]
mod tests {
    use super::is_glass_label;

    #[test]
    fn glaeser_aller_docks_und_popups() {
        for label in ["glass", "glass-2", "pglass", "pglass-14", "search-glass", "start-glass"] {
            assert!(is_glass_label(label), "{label}");
        }
        for label in ["main", "dock-2", "search", "settings", "glass-x", "video"] {
            assert!(!is_glass_label(label), "{label}");
        }
    }
}
