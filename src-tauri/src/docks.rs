//! Ein Dock pro Bildschirm.
//! - Hauptbildschirm: Fenster "main" (aus tauri.conf.json) + Glas "glass".
//! - Jeder weitere Bildschirm: "dock-N" + "glass-N" – gleiche Oberfläche, hier erzeugt.
//!
//! Ändern sich die Bildschirme (an-/abstecken, Auflösung, Skalierung), schickt Windows
//! allen Fenstern WM_DISPLAYCHANGE bzw. WM_DPICHANGED. Dann ordnet `rearrange` die Docks
//! neu – ohne Neustart. Kein Polling: der Wächter-Thread schläft, bis eine Nachricht kommt.

use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::mpsc::{self, Sender};
use std::sync::{Mutex, MutexGuard, OnceLock};
use std::time::Duration;

use tauri::{AppHandle, Emitter, Manager, WebviewUrl, WebviewWindowBuilder};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::UI::Shell::{DefSubclassProc, SetWindowSubclass};
use windows::Win32::UI::WindowsAndMessaging::{WM_DISPLAYCHANGE, WM_DPICHANGED};

use crate::dock_window::{self, DOCK_LABEL, GLASS_LABEL, RESERVED_HEIGHT};
use crate::monitors::{self, Monitor};
use crate::{appbar, taskbar};

#[derive(Clone, Copy)]
struct Dock {
    /// 0 = Haupt-Dock, sonst die Nummer in "dock-N".
    number: usize,
    monitor: Monitor,
}

static DOCKS: Mutex<Vec<Dock>> = Mutex::new(Vec::new());
/// Nächste freie Nummer für ein Neben-Dock. Nummern werden nie wiederverwendet: ein gerade
/// geschlossenes Fenster kann seinen Namen noch kurz belegen.
static NEXT_NUMBER: AtomicUsize = AtomicUsize::new(1);
static CHANGES: OnceLock<Mutex<Sender<()>>> = OnceLock::new();
/// So lange sammeln: beim Anstecken schickt Windows mehrere Meldungen hintereinander.
const SETTLE: Duration = Duration::from_millis(800);

fn dock_label(number: usize) -> String {
    if number == 0 { DOCK_LABEL.to_string() } else { format!("dock-{number}") }
}

/// Glas-Fenster zu einem Dock: "main" → "glass", "dock-2" → "glass-2".
pub fn glass_label(dock: &str) -> String {
    match dock.strip_prefix("dock-") {
        Some(number) => format!("glass-{number}"),
        None => GLASS_LABEL.to_string(),
    }
}

fn docks() -> MutexGuard<'static, Vec<Dock>> {
    DOCKS.lock().unwrap_or_else(|poisoned| poisoned.into_inner())
}

/// Namen aller Dock-Fenster.
pub fn labels() -> Vec<String> {
    docks().iter().map(|d| dock_label(d.number)).collect()
}

/// Läuft auf dem Bildschirm dieses Docks gerade eine Vollbild-App? (Spielmodus pro Bildschirm)
pub fn is_hidden(label: &str) -> bool {
    let monitor = docks().iter().find(|d| dock_label(d.number) == label).map(|d| d.monitor.handle);
    monitor.is_some_and(appbar::is_monitor_hidden)
}

/// Beim Start (Haupt-Thread): Taskleisten verstecken, Haupt-Dock einrichten,
/// Docks für die weiteren Bildschirme anlegen.
pub fn setup(app: &AppHandle, replace_taskbar: bool, reserve_space: bool) -> Result<(), String> {
    start_display_watcher(app.clone());
    let list = monitors::all();
    let primary = *list.first().ok_or("Kein Bildschirm gefunden")?;
    // Platz unten nur freihalten, wenn gewünscht – sonst rutschen Fenster beim Start weg.
    let reserve = if reserve_space { (RESERVED_HEIGHT * primary.scale).round() as i32 } else { 0 };
    if replace_taskbar && let Err(err) = taskbar::hide(reserve) {
        log::error!("Taskleiste ausblenden: {err}");
    }
    let main = app.get_webview_window(DOCK_LABEL).ok_or("Dock-Fenster fehlt")?;
    let hwnd = dock_window::prepare(app, &main, &primary, GLASS_LABEL)?;
    if replace_taskbar {
        // AppBar ist das Dock-Fenster, NICHT das Glas: Das Glas wird beim Hovern ständig
        // verschoben, und jede Bewegung einer AppBar wertet Windows aufwendig aus.
        // SAFETY: setup läuft im Haupt-Thread, der das Dock-Fenster erzeugt hat.
        unsafe { dock_window::forward_appbar_messages(hwnd) };
        if let Err(err) = appbar::register(app, hwnd, reserve) {
            log::error!("AppBar anmelden: {err}");
        }
    }
    docks().push(Dock { number: 0, monitor: primary });
    main.show().map_err(|e| format!("Dock anzeigen: {e}"))?;
    for monitor in list.iter().skip(1) {
        if let Err(err) = create_secondary(app, monitor) {
            log::error!("Dock für weiteren Bildschirm: {err}");
        }
    }
    log::info!("{} Bildschirm(e), {} Dock(s)", list.len(), docks().len());
    Ok(())
}

/// Dock für einen weiteren Bildschirm: gleiche Oberfläche wie das Haupt-Dock.
fn create_secondary(app: &AppHandle, monitor: &Monitor) -> Result<(), String> {
    let number = NEXT_NUMBER.fetch_add(1, Ordering::SeqCst);
    let label = dock_label(number);
    // Gleiche Eigenschaften wie "main" in tauri.conf.json.
    let window = WebviewWindowBuilder::new(app, &label, WebviewUrl::App("/".into()))
        .title("Prisma")
        .decorations(false)
        .transparent(true)
        .always_on_top(true)
        .skip_taskbar(true)
        .resizable(false)
        .maximizable(false)
        .minimizable(false)
        .shadow(false)
        .visible(false)
        .focused(false)
        .disable_drag_drop_handler()
        .additional_browser_args(crate::wallpaper::BROWSER_ARGS)
        .build()
        .map_err(|e| format!("Dock-Fenster {label}: {e}"))?;
    dock_window::prepare(app, &window, monitor, &glass_label(&label))?;
    docks().push(Dock { number, monitor: *monitor });
    window.show().map_err(|e| format!("Dock {label} anzeigen: {e}"))?;
    log::info!("Dock {label} auf Bildschirm bei x={}", monitor.rect.left);
    Ok(())
}

/// Bildschirme haben sich geändert: Haupt-Dock nachziehen, Neben-Docks anpassen.
fn rearrange(app: &AppHandle) {
    let list = monitors::all();
    let Some(primary) = list.first().copied() else {
        log::warn!("Bildschirme neu anordnen: keiner gefunden");
        return;
    };
    // Neue Taskleisten verstecken, Arbeitsbereiche anpassen.
    if let Err(err) = taskbar::apply() {
        log::error!("Taskleisten nach Bildschirmwechsel: {err}");
    }
    if let Some(main) = app.get_webview_window(DOCK_LABEL) {
        if let Err(err) = dock_window::place(&main, &primary) {
            log::error!("Haupt-Dock platzieren: {err}");
        }
        if let Some(dock) = docks().iter_mut().find(|d| d.number == 0) {
            dock.monitor = primary;
        }
    }
    let wanted = &list[1..];
    let existing: Vec<usize> = docks().iter().filter(|d| d.number != 0).map(|d| d.number).collect();
    if existing.len() == wanted.len() {
        // Gleich viele Bildschirme: nur neu platzieren (Auflösung/Skalierung geändert).
        for (&number, monitor) in existing.iter().zip(wanted) {
            if let Some(window) = app.get_webview_window(&dock_label(number))
                && let Err(err) = dock_window::place(&window, monitor)
            {
                log::error!("Dock {number} platzieren: {err}");
            }
            if let Some(dock) = docks().iter_mut().find(|d| d.number == number) {
                dock.monitor = *monitor;
            }
        }
    } else {
        // Bildschirm an- oder abgesteckt: Neben-Docks neu aufbauen.
        for number in existing {
            remove_secondary(app, number);
        }
        for monitor in wanted {
            if let Err(err) = create_secondary(app, monitor) {
                log::error!("Dock für neuen Bildschirm: {err}");
            }
        }
    }
    crate::hyperglass::sync_monitors();
    crate::wallpaper::refit(app);
    // Bildschirm-Handles können sich geändert haben → Spielmodus neu prüfen.
    crate::window_tracker::request_fullscreen_check();
    if let Err(err) = app.emit(appbar::DOCK_RESET_EVENT, ()) {
        log::warn!("Dock-Zurücksetzen nicht gesendet: {err}");
    }
    log::info!("Bildschirme neu angeordnet: {} Bildschirm(e), {} Dock(s)", list.len(), docks().len());
}

fn remove_secondary(app: &AppHandle, number: usize) {
    let label = dock_label(number);
    docks().retain(|d| d.number != number);
    dock_window::forget(&label);
    if let Some(window) = app.get_webview_window(&label)
        && let Err(err) = window.destroy()
    {
        log::error!("Dock {label} schließen: {err}");
    }
    if let Some(glass) = app.get_window(&glass_label(&label))
        && let Err(err) = glass.destroy()
    {
        log::error!("Glas zu {label} schließen: {err}");
    }
    crate::panel_glass::destroy(app, &label);
}

fn start_display_watcher(app: AppHandle) {
    let (tx, rx) = mpsc::channel::<()>();
    if CHANGES.set(Mutex::new(tx)).is_err() {
        return;
    }
    let spawned = std::thread::Builder::new().name("display-watch".into()).spawn(move || {
        while rx.recv().is_ok() {
            std::thread::sleep(SETTLE);
            while rx.try_recv().is_ok() {}
            rearrange(&app);
        }
    });
    if let Err(err) = spawned {
        log::error!("Bildschirm-Wächter startet nicht: {err}");
    }
}

/// Lauscht am Dock-Fenster auf Bildschirm-Änderungen.
///
/// SAFETY: Muss im Thread aufgerufen werden, der das Fenster erzeugt hat.
pub unsafe fn watch_display_changes(hwnd: HWND) {
    unsafe extern "system" fn subclass(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM, _id: usize, _data: usize) -> LRESULT {
        if (msg == WM_DISPLAYCHANGE || msg == WM_DPICHANGED)
            && let Some(changes) = CHANGES.get()
            && let Ok(tx) = changes.lock()
        {
            let _ = tx.send(());
        }
        // SAFETY: Weiterleitung an die normale Fensterprozedur (Tauri passt selbst die Größe an).
        unsafe { DefSubclassProc(hwnd, msg, wparam, lparam) }
    }
    // SAFETY: siehe Funktionskommentar.
    if !unsafe { SetWindowSubclass(hwnd, Some(subclass), 3, 0) }.as_bool() {
        log::warn!("Dock-Fenster: Bildschirm-Änderungen nicht empfangbar");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fensternamen_passen_zusammen() {
        assert_eq!(dock_label(0), "main");
        assert_eq!(dock_label(3), "dock-3");
        assert_eq!(glass_label("main"), "glass");
        assert_eq!(glass_label("dock-3"), "glass-3");
    }
}
