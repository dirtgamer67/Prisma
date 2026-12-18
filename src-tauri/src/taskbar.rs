//! Windows-Taskleiste verstecken und zurückholen.
//!
//! Wichtig: Wir ändern KEINE gespeicherte Windows-Einstellung. Die Taskleiste
//! wird nur unsichtbar gemacht und der Arbeitsbereich (die Fläche für
//! maximierte Fenster) vorübergehend angepasst. Nach Neustart/Abmelden ist
//! alles wieder wie vorher. Dieses Modul nutzen Dock UND Wächter.
//! Betroffen sind ALLE Taskleisten: die des Hauptbildschirms ("Shell_TrayWnd") und die
//! der weiteren Bildschirme ("Shell_SecondaryTrayWnd") – dort liegt ja auch ein Dock.

use std::sync::atomic::{AtomicBool, AtomicI32, AtomicU32, Ordering};

use windows::Win32::Foundation::{HWND, POINT, RECT};
use windows::Win32::Graphics::Gdi::{GetMonitorInfoW, MonitorFromPoint, MonitorFromWindow, MONITORINFO, MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY};
use windows::Win32::UI::Shell::{SHAppBarMessage, ABM_GETSTATE, ABM_GETTASKBARPOS, ABS_AUTOHIDE, APPBARDATA};
use windows::Win32::UI::WindowsAndMessaging::{
    FindWindowExW, GetWindowRect, GetWindowTextW, IsWindowVisible, ShowWindow, SystemParametersInfoW, SPIF_SENDCHANGE, SPI_SETWORKAREA, SW_HIDE, SW_SHOWNA,
};
use windows::core::{w, PCWSTR};

use crate::monitors;

/// Ersetzt Prisma gerade die Taskleiste?
static REPLACING: AtomicBool = AtomicBool::new(false);
/// So viele Pixel unten bleiben für das Dock frei.
static RESERVED_PX: AtomicI32 = AtomicI32::new(0);
/// Wie oft Windows die Taskleiste wieder gezeigt hat (für ein ruhiges Log).
static RESHOW_COUNT: AtomicU32 = AtomicU32::new(0);

// Kanten aus der Windows-API (ABE_*).
const EDGE_LEFT: u32 = 0;
const EDGE_TOP: u32 = 1;
const EDGE_RIGHT: u32 = 2;

pub fn is_replacing() -> bool {
    REPLACING.load(Ordering::SeqCst)
}

/// Titel unseres eigenen „Shell_TrayWnd“ (tray_host.rs) – daran erkennen wir es.
pub const OWN_TRAY_TITLE: &str = "Prisma Tray";

/// Taskleiste des Hauptbildschirms.
fn tray_window() -> Option<HWND> {
    explorer_tray()
}

/// Taskleisten der weiteren Bildschirme.
fn secondary_trays() -> Vec<HWND> {
    let mut found = Vec::new();
    let mut after: Option<HWND> = None;
    for _ in 0..16 {
        // SAFETY: sucht nur nach Fenstern.
        let Ok(hwnd) = (unsafe { FindWindowExW(None, after, w!("Shell_SecondaryTrayWnd"), PCWSTR::null()) }) else { break };
        if hwnd.0.is_null() {
            break;
        }
        found.push(hwnd);
        after = Some(hwnd);
    }
    found
}

/// Das „Shell_TrayWnd“ des Explorers – nicht unser gleichnamiges Tray-Fenster.
pub fn explorer_tray() -> Option<HWND> {
    let mut after: Option<HWND> = None;
    for _ in 0..8 {
        // SAFETY: sucht nur nach Fenstern.
        let hwnd = unsafe { FindWindowExW(None, after, w!("Shell_TrayWnd"), PCWSTR::null()) }.ok()?;
        if hwnd.0.is_null() {
            return None;
        }
        if !is_own_tray(hwnd) {
            return Some(hwnd);
        }
        after = Some(hwnd);
    }
    None
}

fn is_own_tray(hwnd: HWND) -> bool {
    let mut title = [0u16; 32];
    // SAFETY: Puffer mit fester Größe, Windows schreibt höchstens so viel hinein.
    let len = unsafe { GetWindowTextW(hwnd, &mut title) };
    String::from_utf16_lossy(&title[..len.max(0) as usize]) == OWN_TRAY_TITLE
}

/// (ganzer Bildschirm, Arbeitsbereich) des Hauptbildschirms in Pixeln.
pub fn primary_monitor() -> Result<(RECT, RECT), String> {
    let mut info = MONITORINFO { cbSize: std::mem::size_of::<MONITORINFO>() as u32, ..Default::default() };
    // SAFETY: `info` hat die richtige Größe eingetragen.
    let ok = unsafe { GetMonitorInfoW(MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY), &mut info) };
    if ok.as_bool() { Ok((info.rcMonitor, info.rcWork)) } else { Err("Bildschirm-Infos nicht lesbar".into()) }
}

/// Taskleiste verstecken und unten `reserve_px` Pixel für das Dock freihalten.
pub fn hide(reserve_px: i32) -> Result<(), String> {
    RESERVED_PX.store(reserve_px, Ordering::SeqCst);
    REPLACING.store(true, Ordering::SeqCst);
    log::info!("Ersetze die Taskleiste (Dock-Bereich {reserve_px} px)");
    apply().map(|_| ())
}

/// Stellt sicher, dass die Taskleiste versteckt und der Arbeitsbereich richtig ist.
/// Wird erneut aufgerufen, wenn Windows die Taskleiste wieder zeigt (z. B. Explorer-Neustart).
/// Gibt `true` zurück, wenn die Taskleiste tatsächlich sichtbar war.
pub fn apply() -> Result<bool, String> {
    if !is_replacing() {
        return Ok(false);
    }
    let mut was_visible = false;
    if let Some(tray) = tray_window() {
        // SAFETY: Fenster der Taskleiste nur verstecken.
        unsafe {
            if IsWindowVisible(tray).as_bool() {
                was_visible = true;
                let _ = ShowWindow(tray, SW_HIDE);
            }
        }
    }
    for tray in secondary_trays() {
        // SAFETY: Fenster der Taskleiste nur verstecken.
        unsafe {
            if IsWindowVisible(tray).as_bool() {
                was_visible = true;
                let _ = ShowWindow(tray, SW_HIDE);
            }
        }
    }
    let reserve = RESERVED_PX.load(Ordering::SeqCst);
    let (monitor, work) = primary_monitor()?;
    let target = monitors::reserved_area(&monitor, reserve);
    if work != target {
        set_work_area(&target)?;
    }
    // Weitere Bildschirme: ganzer Bildschirm (bzw. Platz fürs Dock, skaliert wie dort üblich).
    let list = monitors::all();
    let primary_scale = list.first().map_or(1.0, |m| m.scale);
    for m in list.iter().filter(|m| !m.primary) {
        let target = monitors::reserved_area(&m.rect, (reserve as f64 * m.scale / primary_scale).round() as i32);
        if m.work != target {
            set_work_area(&target)?;
        }
    }
    Ok(was_visible)
}

/// Taskleiste und ursprünglichen Arbeitsbereich zurückholen.
pub fn restore() -> Result<(), String> {
    REPLACING.store(false, Ordering::SeqCst);
    crate::appbar::remove();
    if let Some(tray) = tray_window() {
        // SAFETY: Fenster der Taskleiste wieder zeigen, ohne es zu aktivieren.
        unsafe {
            let _ = ShowWindow(tray, SW_SHOWNA);
        }
    }
    restore_secondary();
    // Nur ändern, wenn nötig: jede Änderung lässt Windows Fenster neu anordnen.
    let (_, work) = primary_monitor()?;
    let default = default_work_area()?;
    if work != default {
        set_work_area(&default)?;
    }
    Ok(())
}

/// Taskleisten der weiteren Bildschirme zeigen und dort den Arbeitsbereich zurücksetzen.
/// Fehler nur loggen: die anderen Bildschirme sollen trotzdem drankommen.
fn restore_secondary() {
    let autohide = is_autohide();
    let list = monitors::all();
    for tray in secondary_trays() {
        let mut bar = RECT::default();
        // SAFETY: Taskleiste zeigen (ohne Aktivieren), Position und Bildschirm lesen.
        let (monitor, rect_ok) = unsafe {
            let _ = ShowWindow(tray, SW_SHOWNA);
            (MonitorFromWindow(tray, MONITOR_DEFAULTTONEAREST).0 as isize, GetWindowRect(tray, &mut bar).is_ok())
        };
        let Some(m) = list.iter().find(|m| m.handle == monitor) else { continue };
        let default = if autohide || !rect_ok { m.rect } else { monitors::work_without_bar(&m.rect, &bar) };
        if m.work != default && let Err(err) = set_work_area(&default) {
            log::error!("Arbeitsbereich Bildschirm x={}: {err}", m.rect.left);
        }
    }
}

/// Blendet sich die Taskleiste selbst aus („automatisch ausblenden“)? Gilt für alle Bildschirme.
fn is_autohide() -> bool {
    let mut data = APPBARDATA { cbSize: std::mem::size_of::<APPBARDATA>() as u32, ..Default::default() };
    // SAFETY: `data` hat die richtige Größe eingetragen.
    unsafe { SHAppBarMessage(ABM_GETSTATE, &mut data) as u32 & ABS_AUTOHIDE != 0 }
}

/// Wird vom Fenster-Tracker gerufen, wenn irgendein Fenster sichtbar wird.
pub fn on_window_shown(hwnd: HWND) {
    if is_replacing() && (tray_window() == Some(hwnd) || secondary_trays().contains(&hwnd)) {
        match apply() {
            Ok(true) => {
                // Bei "automatisch ausblenden" zeigt Windows sie regelmäßig wieder –
                // nur das erste und dann jedes 60. Mal als Info loggen.
                let count = RESHOW_COUNT.fetch_add(1, Ordering::Relaxed) + 1;
                if count == 1 || count.is_multiple_of(60) {
                    log::info!("Taskleiste war wieder sichtbar – erneut versteckt ({count}×)");
                } else {
                    log::debug!("Taskleiste erneut versteckt ({count}×)");
                }
            }
            Ok(false) => {}
            Err(err) => log::error!("Taskleiste erneut verstecken: {err}"),
        }
    }
}

/// Arbeitsbereich, wie Windows ihn mit sichtbarer Taskleiste hätte.
fn default_work_area() -> Result<RECT, String> {
    let (monitor, _) = primary_monitor()?;
    if is_autohide() {
        return Ok(monitor); // Taskleiste blendet sich selbst aus → ganzer Bildschirm
    }
    let mut data = APPBARDATA { cbSize: std::mem::size_of::<APPBARDATA>() as u32, ..Default::default() };
    // SAFETY: `data` hat die richtige Größe eingetragen.
    unsafe {
        if SHAppBarMessage(ABM_GETTASKBARPOS, &mut data) == 0 {
            return Err("Position der Taskleiste unbekannt".into());
        }
    }
    let bar = data.rc;
    Ok(match data.uEdge {
        EDGE_LEFT => RECT { left: bar.right, ..monitor },
        EDGE_TOP => RECT { top: bar.bottom, ..monitor },
        EDGE_RIGHT => RECT { right: bar.left, ..monitor },
        _ => RECT { bottom: bar.top, ..monitor },
    })
}

fn set_work_area(rect: &RECT) -> Result<(), String> {
    let mut rect = *rect;
    // SAFETY: SPI_SETWORKAREA erwartet einen Zeiger auf ein RECT. Ohne SPIF_UPDATEINIFILE
    // wird nichts dauerhaft gespeichert.
    unsafe { SystemParametersInfoW(SPI_SETWORKAREA, 0, Some(&mut rect as *mut RECT as *mut _), SPIF_SENDCHANGE) }
        .map_err(|e| format!("Arbeitsbereich setzen: {e}"))
}
