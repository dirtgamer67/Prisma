//! Tray-Icons empfangen: Programme schicken ihre Icons (Shell_NotifyIcon) an das erste
//! Fenster der Klasse „Shell_TrayWnd“. Wir legen ein eigenes, unsichtbares an, das vor dem
//! des Explorers liegt, und bitten alle Programme per Rundruf „TaskbarCreated“, ihre Icons
//! neu anzumelden. JEDE Nachricht geht unverändert an die echte Taskleiste weiter – Windows
//! bleibt auf dem gleichen Stand, auch wenn Prisma beendet wird oder abstürzt.
//! Klicks auf ein Icon schicken wir dem Programm so, wie es die Taskleiste täte (tray_click.rs).

use std::sync::atomic::{AtomicBool, AtomicIsize, AtomicU32, Ordering};
use std::sync::{mpsc, Mutex, OnceLock};
use std::time::Duration;

use tauri::{AppHandle, Emitter};
use windows::core::{w, PCWSTR};
use windows::Win32::Foundation::{HWND, LPARAM, LRESULT, WPARAM};
use windows::Win32::System::DataExchange::COPYDATASTRUCT;
use windows::Win32::System::LibraryLoader::GetModuleHandleW;
use windows::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, GetWindowThreadProcessId, DispatchMessageW, FindWindowW, GetMessageW, IsWindow, RegisterClassW,
    RegisterWindowMessageW, SendMessageTimeoutW, SendNotifyMessageW, SetWindowPos, HICON, HWND_BROADCAST,
    HWND_TOPMOST, MSG, SMTO_ABORTIFHUNG, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, WM_COMMAND, WM_COPYDATA, WM_USER,
    WNDCLASSW, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::dock_window::DOCK_LABEL;
use crate::tray_data::{self, TrayIcon, TrayItem, NIF_ICON};

pub const TRAY_EVENT: &str = "tray-changed";
/// WM_COPYDATA-Art „Tray-Icon“ (0 = AppBar, die nur weitergeleitet wird).
const COPYDATA_TRAY: usize = 1;
const FORWARD_TIMEOUT_MS: u32 = 1500;

pub static ICONS: Mutex<Vec<TrayIcon>> = Mutex::new(Vec::new());
static OWN: AtomicIsize = AtomicIsize::new(0);
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
/// Läuft gerade unser eigener Rundruf? (Der kommt auch bei uns selbst an.)
static BROADCASTING: AtomicBool = AtomicBool::new(false);
static CHANGED: OnceLock<mpsc::Sender<()>> = OnceLock::new();

pub fn start(app: AppHandle) {
    let (tx, rx) = mpsc::channel();
    let _ = CHANGED.set(tx);
    let emitter = std::thread::Builder::new().name("tray-events".into()).spawn(move || {
        // Änderungen 80 ms sammeln (animierte Icons schicken viele hintereinander).
        while rx.recv().is_ok() {
            std::thread::sleep(Duration::from_millis(80));
            while rx.try_recv().is_ok() {}
            if let Err(err) = app.emit_to(DOCK_LABEL, TRAY_EVENT, items()) {
                log::error!("Tray-Icons melden: {err}");
            }
        }
    });
    let host = std::thread::Builder::new().name("tray-host".into()).spawn(|| {
        if let Err(err) = run() {
            log::error!("Tray-Icons: {err}");
        }
    });
    if let Err(err) = emitter.and(host) {
        log::error!("Tray-Icons starten: {err}");
    }
}

/// Sichtbare Icons; Icons von Programmen, die es nicht mehr gibt, fallen dabei weg.
pub fn items() -> Vec<TrayItem> {
    let Ok(mut icons) = ICONS.lock() else { return Vec::new() };
    // SAFETY: IsWindow prüft nur, ob das Handle noch zu einem Fenster gehört.
    icons.retain(|i| unsafe { IsWindow(Some(owner_of(i))) }.as_bool());
    // Bei jeder Änderung frisch gelesen (kein Polling): ändert der Nutzer die Auswahl in Windows,
    // gilt sie beim nächsten Tray-Ereignis bzw. beim nächsten Start.
    let entries = crate::tray_promotion::read();
    tray_data::visible(&icons, |icon| {
        exe_of(icon).is_some_and(|exe| crate::tray_promotion::is_promoted(&entries, &exe))
    })
}

fn exe_of(icon: &TrayIcon) -> Option<String> {
    let mut pid = 0u32;
    // SAFETY: Ausgabeplatz ist gültig; das Fenster gibt es (oben geprüft).
    unsafe { GetWindowThreadProcessId(owner_of(icon), Some(&mut pid)) };
    crate::win32::process_path(pid)
}

pub fn owner_of(icon: &TrayIcon) -> HWND {
    HWND(icon.hwnd as i32 as isize as *mut _) // 32-Bit-Handle → vorzeichenrichtig erweitern
}

fn run() -> Result<(), String> {
    // SAFETY: Fensterklasse + unsichtbares Fenster dieses Threads anlegen; Texte sind statisch.
    let hwnd = unsafe {
        let instance = GetModuleHandleW(None).map_err(|e| format!("Modul: {e}"))?;
        TASKBAR_CREATED.store(RegisterWindowMessageW(w!("TaskbarCreated")), Ordering::SeqCst);
        let class = WNDCLASSW { lpfnWndProc: Some(window_proc), hInstance: instance.into(), lpszClassName: w!("Shell_TrayWnd"), ..Default::default() };
        if RegisterClassW(&class) == 0 {
            return Err("Fensterklasse Shell_TrayWnd nicht registrierbar".into());
        }
        let title: Vec<u16> = crate::taskbar::OWN_TRAY_TITLE.encode_utf16().chain([0]).collect();
        CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_TOPMOST, w!("Shell_TrayWnd"), PCWSTR(title.as_ptr()), WS_POPUP, 0, 0, 0, 0, None, None, Some(instance.into()), None)
            .map_err(|e| format!("Tray-Fenster: {e}"))?
    };
    OWN.store(hwnd.0 as isize, Ordering::SeqCst);
    raise_and_announce();
    let mut msg = MSG::default();
    // SAFETY: normale Nachrichtenschleife dieses Threads.
    while unsafe { GetMessageW(&mut msg, None, 0, 0) }.as_bool() {
        // SAFETY: msg kommt gerade von GetMessageW.
        unsafe { DispatchMessageW(&msg) };
    }
    Ok(())
}

fn own() -> HWND {
    HWND(OWN.load(Ordering::SeqCst) as *mut _)
}

/// Vor das Explorer-Fenster legen und alle Programme ihre Icons neu anmelden lassen.
pub fn raise_and_announce() {
    let hwnd = own();
    if hwnd.0.is_null() {
        return;
    }
    // SAFETY: eigenes Fenster; Rundruf ohne Zeiger, kehrt sofort zurück.
    unsafe {
        if let Err(err) = SetWindowPos(hwnd, Some(HWND_TOPMOST), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) {
            log::warn!("Tray-Fenster nach vorn: {err}");
        }
        let first = FindWindowW(w!("Shell_TrayWnd"), PCWSTR::null()).ok();
        if first != Some(hwnd) {
            log::warn!("Tray-Fenster liegt nicht vorn – Icons kommen evtl. nicht an");
        }
        BROADCASTING.store(true, Ordering::SeqCst);
        if let Err(err) = SendNotifyMessageW(HWND_BROADCAST, TASKBAR_CREATED.load(Ordering::SeqCst), WPARAM(0), LPARAM(0)) {
            log::error!("Rundruf TaskbarCreated: {err}");
        }
        BROADCASTING.store(false, Ordering::SeqCst);
    }
    log::info!("Tray-Fenster bereit, Programme melden ihre Icons neu an");
}

/// Nachricht unverändert an die echte Taskleiste geben (mit Zeitlimit, falls sie hängt).
fn forward(msg: u32, wparam: WPARAM, lparam: LPARAM) -> Option<LRESULT> {
    let explorer = crate::taskbar::explorer_tray()?;
    let mut result = 0usize;
    // SAFETY: WM_COPYDATA wird von Windows zwischen Prozessen kopiert; andere Nachrichten
    // gehen genauso weiter, wie das Programm sie an „Shell_TrayWnd“ geschickt hat.
    let ok = unsafe { SendMessageTimeoutW(explorer, msg, wparam, lparam, SMTO_ABORTIFHUNG, FORWARD_TIMEOUT_MS, Some(&mut result)) };
    (ok.0 != 0).then_some(LRESULT(result as isize))
}

unsafe extern "system" fn window_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    if msg == WM_COPYDATA && lparam.0 != 0 {
        let forwarded = forward(msg, wparam, lparam);
        // SAFETY: Bei WM_COPYDATA zeigt lparam auf ein COPYDATASTRUCT, gültig während des Aufrufs.
        let data = unsafe { &*(lparam.0 as *const COPYDATASTRUCT) };
        if data.dwData == COPYDATA_TRAY && !data.lpData.is_null() {
            // SAFETY: lpData/cbData beschreiben den kopierten Speicherblock.
            let bytes = unsafe { std::slice::from_raw_parts(data.lpData as *const u8, data.cbData as usize) };
            if let Some(message) = tray_data::parse(bytes) {
                return LRESULT(handle(&message) as isize);
            }
        }
        return forwarded.unwrap_or(LRESULT(0));
    }
    let taskbar_created = TASKBAR_CREATED.load(Ordering::SeqCst);
    if msg == taskbar_created && taskbar_created != 0 {
        // Der Explorer wurde neu gestartet: wieder nach vorn und neu anmelden lassen.
        if !BROADCASTING.load(Ordering::SeqCst) {
            log::info!("Explorer neu gestartet – Tray-Fenster wieder nach vorn");
            raise_and_announce();
        }
        return LRESULT(0);
    }
    if msg == WM_COMMAND || (WM_USER..0xC000).contains(&msg) {
        return forward(msg, wparam, lparam).unwrap_or(LRESULT(0));
    }
    // SAFETY: Standardbehandlung für alle übrigen Nachrichten.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

fn handle(message: &tray_data::TrayMessage) -> bool {
    let data = &message.data;
    // Icon sofort umwandeln – das Handle gehört dem Programm und kann gleich ungültig sein.
    let icon = (data.flags & NIF_ICON != 0 && data.hicon != 0)
        .then(|| crate::icons::hicon_data_url(HICON(data.hicon as i32 as isize as *mut _)))
        .and_then(|result| result.inspect_err(|e| log::debug!("Tray-Icon umwandeln: {e}")).ok());
    let accepted = match ICONS.lock() {
        Ok(mut icons) => tray_data::apply(&mut icons, message.message, data, icon),
        Err(_) => false,
    };
    if accepted && let Some(changed) = CHANGED.get() {
        let _ = changed.send(());
    }
    accepted
}

/// Nach einer Änderung von außen (z. B. Icon weg) die Oberfläche benachrichtigen.
pub fn notify_changed() {
    if let Some(changed) = CHANGED.get() {
        let _ = changed.send(());
    }
}
