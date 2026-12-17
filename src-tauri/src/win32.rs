//! Kleine Helfer rund um Win32-Aufrufe, damit die anderen Module lesbar bleiben.
//! `unsafe` heißt in Rust: "Hier ruft der Code Windows direkt auf, der Compiler
//! kann das nicht prüfen" – deshalb halten wir diese Stellen kurz.

use std::ffi::c_void;

use windows::Win32::Foundation::{CloseHandle, HWND, LPARAM};
use windows::Win32::Graphics::Dwm::{DwmGetWindowAttribute, DWMWA_CLOAKED};
use windows::Win32::System::Threading::{
    OpenProcess, QueryFullProcessImageNameW, PROCESS_NAME_WIN32, PROCESS_QUERY_LIMITED_INFORMATION,
};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumChildWindows, EnumWindows, GetAncestor, GetClassNameW, GetWindow, GetWindowLongPtrW,
    GetWindowTextLengthW, GetWindowThreadProcessId, GA_ROOT, GWL_EXSTYLE, GW_OWNER,
};
use windows::core::{BOOL, PWSTR};

use crate::window_filter::WindowInfo;

/// Fenster-Handles speichern wir als Zahl, damit sie zwischen Threads
/// und zur Oberfläche wandern können.
pub fn to_raw(hwnd: HWND) -> isize {
    hwnd.0 as isize
}

pub fn from_raw(raw: isize) -> HWND {
    HWND(raw as *mut c_void)
}

/// Rust-Text → nullterminierter UTF-16-Text, wie Windows ihn erwartet.
pub fn to_wide(text: &str) -> Vec<u16> {
    text.encode_utf16().chain(std::iter::once(0)).collect()
}

/// Alle obersten Fenster, von vorne nach hinten (Z-Reihenfolge).
pub fn top_level_windows() -> Vec<HWND> {
    unsafe extern "system" fn collect(hwnd: HWND, lparam: LPARAM) -> BOOL {
        // SAFETY: lparam zeigt auf den Vec unten, der während EnumWindows lebt.
        let list = unsafe { &mut *(lparam.0 as *mut Vec<HWND>) };
        list.push(hwnd);
        BOOL(1)
    }
    let mut list: Vec<HWND> = Vec::new();
    // SAFETY: Der Callback greift nur auf `list` zu.
    let result = unsafe { EnumWindows(Some(collect), LPARAM(&mut list as *mut _ as isize)) };
    if let Err(err) = result {
        log::error!("EnumWindows fehlgeschlagen: {err}");
    }
    list
}

pub fn is_top_level(hwnd: HWND) -> bool {
    // SAFETY: GetAncestor verträgt auch ungültige Handles.
    unsafe { GetAncestor(hwnd, GA_ROOT) == hwnd }
}

/// Sammelt alles, was `window_filter` braucht.
pub fn window_info(hwnd: HWND) -> WindowInfo {
    // SAFETY: Alle Aufrufe lesen nur Eigenschaften und vertragen ungültige Handles.
    unsafe {
        let mut cloaked: u32 = 0;
        let _ = DwmGetWindowAttribute(
            hwnd,
            DWMWA_CLOAKED,
            &mut cloaked as *mut u32 as *mut c_void,
            std::mem::size_of::<u32>() as u32,
        );
        let mut pid = 0u32;
        GetWindowThreadProcessId(hwnd, Some(&mut pid));
        let mut class = [0u16; 128];
        let class_len = GetClassNameW(hwnd, &mut class).max(0) as usize;
        WindowInfo {
            visible: windows::Win32::UI::WindowsAndMessaging::IsWindowVisible(hwnd).as_bool(),
            cloaked: cloaked != 0,
            has_owner: GetWindow(hwnd, GW_OWNER).map(|o| !o.0.is_null()).unwrap_or(false),
            ex_style: GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32,
            title_len: GetWindowTextLengthW(hwnd),
            class_name: String::from_utf16_lossy(&class[..class_len]),
            pid,
        }
    }
}

/// Voller Pfad der .exe eines Prozesses, z. B. `C:\Windows\explorer.exe`.
/// `None`, wenn Windows den Zugriff verweigert (z. B. Systemprozesse) – das ist normal.
pub fn process_path(pid: u32) -> Option<String> {
    // SAFETY: Handle wird unten immer geschlossen, Puffer ist groß genug.
    unsafe {
        let handle = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, false, pid).ok()?;
        let mut buffer = [0u16; 1024];
        let mut size = buffer.len() as u32;
        let result = QueryFullProcessImageNameW(handle, PROCESS_NAME_WIN32, PWSTR(buffer.as_mut_ptr()), &mut size);
        if let Err(err) = CloseHandle(handle) {
            log::warn!("Prozess-Handle nicht geschlossen: {err}");
        }
        result.ok()?;
        Some(String::from_utf16_lossy(&buffer[..size as usize]))
    }
}

/// Store-Apps (z. B. Rechner) laufen in einem Rahmen von `ApplicationFrameHost.exe`.
/// Die echte App steckt in einem Kindfenster mit anderer Prozess-ID.
pub fn uwp_app_pid(frame: HWND, host_pid: u32) -> Option<u32> {
    struct Search {
        host_pid: u32,
        found: Option<u32>,
    }
    unsafe extern "system" fn check(child: HWND, lparam: LPARAM) -> BOOL {
        // SAFETY: lparam zeigt auf `search` unten.
        let search = unsafe { &mut *(lparam.0 as *mut Search) };
        let mut pid = 0u32;
        // SAFETY: liest nur die Prozess-ID.
        unsafe { GetWindowThreadProcessId(child, Some(&mut pid)) };
        if pid != 0 && pid != search.host_pid {
            search.found = Some(pid);
            return BOOL(0); // gefunden → Suche beenden
        }
        BOOL(1)
    }
    let mut search = Search { host_pid, found: None };
    // SAFETY: Der Callback greift nur auf `search` zu.
    let _ = unsafe { EnumChildWindows(Some(frame), Some(check), LPARAM(&mut search as *mut _ as isize)) };
    search.found
}
