//! Fenster der Schnellsuche (Route `/search`, siehe popup_window.rs).
//! Öffnen: Lupe im Dock oder Alt+Leertaste (RegisterHotKey, nur solange Prisma läuft).

use tauri::AppHandle;
use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, MOD_ALT, MOD_NOREPEAT, VK_SPACE};
use windows::Win32::UI::WindowsAndMessaging::{GetMessageW, MSG, WM_HOTKEY};

use crate::popup_window::{self, Placement, Popup};

pub const SEARCH: Popup = Popup {
    label: "search",
    route: "search",
    title: "Prisma Suche",
    width: 680.0,
    height: 560.0,
    opened_event: "search-opened",
};
const HOTKEY_ID: i32 = 7;

pub fn create(app: &AppHandle) -> Result<(), String> {
    popup_window::create(app, &SEARCH)?;
    start_hotkey(app.clone());
    Ok(())
}

pub fn toggle(app: &AppHandle) -> Result<(), String> {
    popup_window::toggle(app, &SEARCH, Placement::Center)
}

/// Alt+Leertaste in eigenem Thread mit Nachrichtenschleife (kein Polling).
fn start_hotkey(app: AppHandle) {
    let spawned = std::thread::Builder::new().name("search-hotkey".into()).spawn(move || {
        // SAFETY: Thread-Hotkey ohne Fenster; WM_HOTKEY kommt in die Schleife dieses Threads.
        if let Err(err) = unsafe { RegisterHotKey(None, HOTKEY_ID, MOD_ALT | MOD_NOREPEAT, u32::from(VK_SPACE.0)) } {
            log::warn!("Alt+Leertaste für die Suche ist schon belegt: {err}");
            return;
        }
        let mut msg = MSG::default();
        // SAFETY: normale Nachrichtenschleife dieses Threads.
        while unsafe { GetMessageW(&mut msg, None, 0, 0) }.as_bool() {
            if msg.message == WM_HOTKEY
                && msg.wParam.0 == HOTKEY_ID as usize
                && let Err(err) = toggle(&app)
            {
                log::error!("{err}");
            }
        }
    });
    if let Err(err) = spawned {
        log::error!("Such-Tastenkürzel: {err}");
    }
}
