//! Musikvideo-Fenster hinter den Desktop-Icons (wie ein Live-Hintergrund).
//!
//! Windows malt den Hintergrund in ein Fenster der Klasse "WorkerW". Die Nachricht
//! 0x052C an "Progman" legt eine Ebene zwischen Hintergrund und Icons an – dort
//! hängen wir unser Fenster als Kind-Fenster ein. Nichts davon wird gespeichert:
//! Beendet sich Prisma, malt Windows einfach wieder den normalen Hintergrund.

use tauri::{AppHandle, Manager, WebviewUrl, WebviewWindow, WebviewWindowBuilder};
use windows::core::w;
use windows::Win32::Foundation::{HWND, LPARAM, POINT, WPARAM};
use windows::Win32::Graphics::Gdi::ScreenToClient;
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, FindWindowExW, FindWindowW, GetParent, GetWindowLongPtrW, SendMessageTimeoutW, SetParent, SetWindowLongPtrW,
    SetWindowPos, GWL_EXSTYLE, GWL_STYLE, HWND_TOP, SMTO_NORMAL, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SWP_NOZORDER,
    WS_CAPTION, WS_CHILD, WS_EX_APPWINDOW, WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP, WS_SYSMENU, WS_THICKFRAME,
};
use windows::core::BOOL;

use crate::taskbar;

pub const VIDEO_LABEL: &str = "video";
/// Muss genau zu tauri.conf.json (Fenster "main") passen: alle Fenster teilen sich eine WebView2-Umgebung.
pub const BROWSER_ARGS: &str = "--disable-features=msWebOOUI,msPdfOOUI,msSmartScreenProtection,CalculateNativeWinOcclusion";
/// Undokumentiert, aber seit Windows 7 von allen Live-Hintergrund-Programmen genutzt.
const SPAWN_WORKERW: u32 = 0x052C;

/// Video-Fenster anlegen (unsichtbar) und hinter die Icons hängen.
pub fn create(app: &AppHandle) -> Result<(), String> {
    let window = WebviewWindowBuilder::new(app, VIDEO_LABEL, WebviewUrl::App("video".into()))
        .title("Prisma Musikvideo")
        .decorations(false)
        .skip_taskbar(true)
        .resizable(false)
        .shadow(false)
        .transparent(true)
        .focused(false)
        .visible(false)
        .additional_browser_args(BROWSER_ARGS)
        .build()
        .map_err(|e| format!("Video-Fenster: {e}"))?;
    crate::webview_memory::set_saving(&window, true); // bis der Musik-Modus es zeigt
    let hwnd = HWND(window.hwnd().map_err(|e| format!("Video-Handle: {e}"))?.0); // Tauri nutzt eine ältere windows-Crate
    attach_behind_icons(hwnd)
}

/// Zeigen, sobald ein Video läuft; verstecken, wenn keins da ist (dann sieht man den Hintergrund).
pub fn set_visible(app: &AppHandle, visible: bool) -> Result<(), String> {
    // Musik nur mithören, solange der Musik-Modus zu sehen ist (Rand + Balken bewegen sich).
    crate::audio_capture::set_scene(app, visible);
    let window = video_window(app)?;
    crate::webview_memory::set_saving(&window, !visible);
    if !visible {
        return window.hide().map_err(|e| format!("Video-Fenster verstecken: {e}"));
    }
    window.show().map_err(|e| format!("Video-Fenster zeigen: {e}"))?;
    // Innerhalb der Hintergrund-Ebene nach oben – über ein Hintergrundbild oder
    // ein Live-Wallpaper-Programm, aber die ganze Ebene liegt unter den Icons.
    let hwnd = HWND(window.hwnd().map_err(|e| format!("Video-Handle: {e}"))?.0);
    raise_within_wallpaper(hwnd);
    Ok(())
}

fn raise_within_wallpaper(hwnd: HWND) {
    // SAFETY: nur unser eigenes Fenster in der Reihenfolge seiner Geschwister verschieben.
    if let Err(err) = unsafe { SetWindowPos(hwnd, Some(HWND_TOP), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) } {
        log::warn!("Video-Fenster nach oben legen: {err}");
    }
}

fn video_window(app: &AppHandle) -> Result<WebviewWindow, String> {
    app.get_webview_window(VIDEO_LABEL).ok_or_else(|| "Video-Fenster fehlt".to_string())
}

fn attach_behind_icons(hwnd: HWND) -> Result<(), String> {
    // SAFETY: nur Fenster suchen und unser eigenes Fenster umhängen/verschieben.
    unsafe {
        let progman = FindWindowW(w!("Progman"), None).map_err(|e| format!("Progman nicht gefunden: {e}"))?;
        let mut result = 0usize;
        if SendMessageTimeoutW(progman, SPAWN_WORKERW, WPARAM(0xD), LPARAM(1), SMTO_NORMAL, 1000, Some(&mut result)).0 == 0 {
            log::warn!("Progman hat auf 0x052C nicht geantwortet");
        }
        make_child_style(hwnd);

        // Windows 11 ab 24H2: Hintergrund (WorkerW) und Icons (SHELLDLL_DefView) sind Kinder
        // von Progman. Direkt unter Progman malt WebView2 trotzdem über die Icons –
        // deshalb IN den Hintergrund (wie Live-Wallpaper-Programme es auch machen).
        let parent = if let Ok(background) = FindWindowExW(Some(progman), None, w!("WorkerW"), None) {
            SetParent(hwnd, Some(background)).map_err(|e| format!("Video-Fenster einhängen: {e}"))?;
            raise_within_wallpaper(hwnd);
            log::info!("Musikvideo-Ebene: Windows-11-Aufbau (im Hintergrund-WorkerW)");
            background
        } else {
            // Älterer Aufbau: das WorkerW direkt hinter dem Fenster mit den Icons.
            let mut icons_host = HWND::default();
            let _ = EnumWindows(Some(find_icons_host), LPARAM(&mut icons_host as *mut HWND as isize));
            let worker = FindWindowExW(None, Some(icons_host), w!("WorkerW"), None)
                .map_err(|e| format!("WorkerW nicht gefunden: {e}"))?;
            SetParent(hwnd, Some(worker)).map_err(|e| format!("Video-Fenster einhängen: {e}"))?;
            raise_within_wallpaper(hwnd);
            log::info!("Musikvideo-Ebene: klassischer Aufbau (WorkerW)");
            worker
        };
        cover_primary_monitor(hwnd, parent)
    }
}

/// Nach einem Bildschirmwechsel: Video-Ebene wieder genau über den Hauptbildschirm legen.
pub fn refit(app: &AppHandle) {
    let Ok(window) = video_window(app) else { return };
    let Ok(handle) = window.hwnd() else { return };
    let hwnd = HWND(handle.0); // Tauri nutzt eine ältere windows-Crate
    // SAFETY: eigenes Kind-Fenster; Eltern-Fenster nur abfragen.
    let result = unsafe { GetParent(hwnd).map_err(|e| format!("Eltern-Fenster: {e}")).and_then(|parent| cover_primary_monitor(hwnd, parent)) };
    if let Err(err) = result {
        log::warn!("Musikvideo-Ebene anpassen: {err}");
    }
}

/// Aus dem freien Fenster ein Kind-Fenster machen: kein Rahmen, nie aktiv, nicht in Alt+Tab.
unsafe fn make_child_style(hwnd: HWND) {
    // SAFETY: Stil unseres eigenen Fensters ändern.
    unsafe {
        let style = GetWindowLongPtrW(hwnd, GWL_STYLE) as u32;
        let remove = WS_POPUP.0 | WS_CAPTION.0 | WS_THICKFRAME.0 | WS_SYSMENU.0;
        SetWindowLongPtrW(hwnd, GWL_STYLE, ((style & !remove) | WS_CHILD.0) as isize);
        let ex = GetWindowLongPtrW(hwnd, GWL_EXSTYLE) as u32;
        SetWindowLongPtrW(hwnd, GWL_EXSTYLE, ((ex & !WS_EX_APPWINDOW.0) | WS_EX_TOOLWINDOW.0 | WS_EX_NOACTIVATE.0) as isize);
    }
}

/// Kind-Fenster rechnen in Koordinaten des Eltern-Fensters (das alle Bildschirme umfasst).
unsafe fn cover_primary_monitor(hwnd: HWND, parent: HWND) -> Result<(), String> {
    let (monitor, _) = taskbar::primary_monitor()?;
    let mut origin = POINT { x: monitor.left, y: monitor.top };
    // SAFETY: Punkt umrechnen und unser Fenster verschieben.
    unsafe {
        let _ = ScreenToClient(parent, &mut origin);
        SetWindowPos(
            hwnd,
            None,
            origin.x,
            origin.y,
            monitor.right - monitor.left,
            monitor.bottom - monitor.top,
            SWP_NOZORDER | SWP_NOACTIVATE,
        )
        .map_err(|e| format!("Video-Fenster platzieren: {e}"))
    }
}

/// EnumWindows-Rückruf: merkt sich das Fenster, das die Desktop-Icons enthält.
unsafe extern "system" fn find_icons_host(hwnd: HWND, found: LPARAM) -> BOOL {
    // SAFETY: `found` zeigt auf das HWND in attach_behind_icons, das während EnumWindows lebt.
    unsafe {
        if FindWindowExW(Some(hwnd), None, w!("SHELLDLL_DefView"), None).is_ok() {
            *(found.0 as *mut HWND) = hwnd;
            return BOOL(0); // gefunden → aufhören
        }
    }
    BOOL(1)
}
