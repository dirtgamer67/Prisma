//! Klick außerhalb des Docks erkennen (Kontrollzentrum soll dann zugehen).
//! Klicks auf andere Fenster bekommt das Dock nicht mit – deshalb ein Maus-Haken
//! (`WH_MOUSE_LL`). Er läuft NUR, solange ein Panel offen ist, in einem eigenen Thread
//! mit Nachrichtenschleife (Windows ruft uns bei jedem Mausereignis auf, kein Polling).

use std::sync::atomic::{AtomicIsize, Ordering};
use std::sync::{mpsc, Mutex, OnceLock};

use tauri::{AppHandle, Emitter, Manager};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, POINT, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::WindowsAndMessaging::{
    CallNextHookEx, DispatchMessageW, GetAncestor, GetMessageW, PostThreadMessageW, SetWindowsHookExW,
    UnhookWindowsHookEx, WindowFromPoint, GA_ROOT, MSG, MSLLHOOKSTRUCT, WH_MOUSE_LL, WM_LBUTTONDOWN, WM_MBUTTONDOWN,
    WM_QUIT, WM_RBUTTONDOWN,
};

use crate::dock_window::DOCK_LABEL;

pub const OUTSIDE_CLICK_EVENT: &str = "outside-click";

static APP: OnceLock<AppHandle> = OnceLock::new();
static DOCK_HWND: AtomicIsize = AtomicIsize::new(0);
/// Thread-ID des laufenden Hakens (None = aus).
static WATCHER: Mutex<Option<u32>> = Mutex::new(None);

/// Haken ein- oder ausschalten. Mehrfaches Einschalten ist harmlos.
pub fn set_watching(app: &AppHandle, on: bool) -> Result<(), String> {
    let mut watcher = WATCHER.lock().map_err(|_| "Klick-Wächter: Sperre kaputt".to_string())?;
    if on {
        if watcher.is_some() {
            return Ok(());
        }
        let dock = app.get_webview_window(DOCK_LABEL).ok_or("Dock-Fenster fehlt")?;
        let hwnd = dock.hwnd().map_err(|e| format!("Dock-Fenster: {e}"))?;
        DOCK_HWND.store(hwnd.0 as isize, Ordering::Relaxed);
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
    // SAFETY: Bei WH_MOUSE_LL zeigt lparam auf ein MSLLHOOKSTRUCT (gültig während des Aufrufs).
    let outside = code >= 0 && button && !hits_dock(unsafe { (*(lparam.0 as *const MSLLHOOKSTRUCT)).pt });
    if let (true, Some(app)) = (outside, APP.get())
        && let Err(err) = app.emit_to(DOCK_LABEL, OUTSIDE_CLICK_EVENT, ())
    {
        log::error!("Klick außerhalb nicht gemeldet: {err}");
    }
    // SAFETY: Ereignis immer weiterreichen – der Klick soll ganz normal ankommen.
    unsafe { CallNextHookEx(None, code, wparam, lparam) }
}

/// Liegt der Punkt auf dem sichtbaren Dock? Außerhalb der Fensterregion liefert
/// WindowFromPoint das Fenster dahinter – durchsichtige Stellen zählen also nicht.
fn hits_dock(point: POINT) -> bool {
    // SAFETY: reine Abfragen ohne Zeiger.
    let root = unsafe { GetAncestor(WindowFromPoint(point), GA_ROOT) };
    root == HWND(DOCK_HWND.load(Ordering::Relaxed) as *mut _)
}
