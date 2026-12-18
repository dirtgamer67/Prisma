//! Klick außerhalb des Docks erkennen (Kontrollzentrum soll dann zugehen).
//! Klicks auf andere Fenster bekommt das Dock nicht mit – deshalb ein Maus-Haken
//! (`WH_MOUSE_LL`). Er läuft NUR, solange in einem Dock ein Panel offen ist, in einem eigenen
//! Thread mit Nachrichtenschleife (Windows ruft uns bei jedem Mausereignis auf, kein Polling).
//!
//! Das Ereignis geht an alle Docks, mit dem Namen des Docks, auf das geklickt wurde
//! (oder `null`). Jedes Dock schließt seine Panels, wenn der Klick nicht ihm galt.

use std::sync::{mpsc, Mutex, OnceLock};

use tauri::{AppHandle, Emitter, Manager};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetAncestor, GetMessageW, PostThreadMessageW, SetWindowsHookExW,
    UnhookWindowsHookEx, WindowFromPoint, GA_ROOT, MSG, MSLLHOOKSTRUCT, WH_MOUSE_LL, WM_LBUTTONDOWN, WM_MBUTTONDOWN,
    WM_QUIT, WM_RBUTTONDOWN,
};

pub const OUTSIDE_CLICK_EVENT: &str = "outside-click";

static APP: OnceLock<AppHandle> = OnceLock::new();
/// Alle Dock-Fenster: (Handle, Name).
static DOCK_WINDOWS: Mutex<Vec<(isize, String)>> = Mutex::new(Vec::new());
/// Docks, in denen gerade ein Panel offen ist.
static WATCHING: Mutex<Vec<String>> = Mutex::new(Vec::new());
/// Thread-ID des laufenden Hakens (None = aus).
static WATCHER: Mutex<Option<u32>> = Mutex::new(None);

/// Dock `label` braucht den Haken (Panel offen) oder nicht mehr. Er läuft, solange
/// mindestens ein Dock ihn braucht. Mehrfaches Einschalten ist harmlos.
pub fn set_watching(app: &AppHandle, label: &str, on: bool) -> Result<(), String> {
    let mut watching = WATCHING.lock().map_err(|_| "Klick-Wächter: Sperre kaputt".to_string())?;
    watching.retain(|l| l != label);
    if on {
        watching.push(label.to_string());
        remember_docks(app);
    }
    let mut watcher = WATCHER.lock().map_err(|_| "Klick-Wächter: Sperre kaputt".to_string())?;
    if !watching.is_empty() {
        if watcher.is_some() {
            return Ok(());
        }
        let _ = APP.set(app.clone());
        let (tx, rx) = mpsc::channel();
        std::thread::Builder::new()
            .name("outside-click".into())
            .spawn(move || run(tx))
            .map_err(|e| format!("Klick-Wächter startet nicht: {e}"))?;
        let thread_id = rx.recv().map_err(|_| "Klick-Wächter startet nicht".to_string())??;
        *watcher = Some(thread_id);
    } else if let Some(thread_id) = watcher.take() {
        // SAFETY: WM_QUIT an den eigenen Wächter-Thread beendet seine Nachrichtenschleife.
        unsafe { PostThreadMessageW(thread_id, WM_QUIT, WPARAM(0), LPARAM(0)) }
            .map_err(|e| format!("Klick-Wächter stoppt nicht: {e}"))?;
    }
    Ok(())
}

fn run(started: mpsc::Sender<Result<u32, String>>) {
    // SAFETY: Haken mit eigener Rückruffunktion; Low-Level-Haken brauchen kein Modul-Handle.
    let hook = match unsafe { SetWindowsHookExW(WH_MOUSE_LL, Some(on_mouse), None, 0) } {
        Ok(hook) => hook,
        Err(err) => {
            let _ = started.send(Err(format!("Maus-Haken nicht möglich: {err}")));
            return;
        }
    };
    // SAFETY: einfache Abfrage der eigenen Thread-ID.
    let _ = started.send(Ok(unsafe { GetCurrentThreadId() }));
    let mut msg = MSG::default();
    // SAFETY: normale Nachrichtenschleife dieses Threads; endet mit WM_QUIT.
    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.as_bool() {
        // SAFETY: msg kommt gerade von GetMessageW.
        unsafe { DispatchMessageW(&msg) };
    }
    // SAFETY: Haken stammt von SetWindowsHookExW oben.
    if let Err(err) = unsafe { UnhookWindowsHookEx(hook) } {
        log::error!("Maus-Haken ließ sich nicht entfernen: {err}");
    }
}

unsafe extern "system" fn on_mouse(code: i32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    let button = matches!(wparam.0 as u32, WM_LBUTTONDOWN | WM_RBUTTONDOWN | WM_MBUTTONDOWN);
    if code >= 0 && button && let Some(app) = APP.get() {
        // SAFETY: Bei WH_MOUSE_LL zeigt lparam auf ein MSLLHOOKSTRUCT (gültig während des Aufrufs).
        let clicked = dock_at(unsafe { (*(lparam.0 as *const MSLLHOOKSTRUCT)).pt });
        if let Err(err) = app.emit(OUTSIDE_CLICK_EVENT, clicked) {
            log::error!("Klick außerhalb nicht gemeldet: {err}");
        }
    }
    // SAFETY: Ereignis immer weiterreichen – der Klick soll ganz normal ankommen.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// Alle Dock-Fenster merken (es können Bildschirme dazugekommen sein).
fn remember_docks(app: &AppHandle) {
    let docks: Vec<(isize, String)> = crate::docks::labels()
        .into_iter()
        .filter_map(|label| {
            let hwnd = app.get_webview_window(&label)?.hwnd().ok()?;
            Some((hwnd.0 as isize, label))
        })
        .collect();
    if let Ok(mut list) = DOCK_WINDOWS.lock() {
        *list = docks;
    }
}

/// Auf welchem sichtbaren Dock liegt der Punkt? Außerhalb der Fensterregion liefert
/// WindowFromPoint das Fenster dahinter – durchsichtige Stellen zählen also nicht.
fn dock_at(point: POINT) -> Option<String> {
    // SAFETY: reine Abfragen ohne Zeiger.
    let root = unsafe { GetAncestor(WindowFromPoint(point), GA_ROOT) };
    let list = DOCK_WINDOWS.lock().ok()?;
    list.iter().find(|(hwnd, _)| HWND(*hwnd as *mut _) == root).map(|(_, label)| label.clone())
}
