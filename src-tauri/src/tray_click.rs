//! Klick auf ein Tray-Icon im Dock an das Programm weitergeben – genauso, wie die
//! Windows-Taskleiste es täte (Rückruf-Nachricht an das Fenster des Programms).

use windows::Win32::Foundation::{LPARAM, POINT, WPARAM};
use windows::Win32::UI::WindowsAndMessaging::{
    AllowSetForegroundWindow, GetCursorPos, GetWindowThreadProcessId, IsWindow, PostMessageW, WM_CONTEXTMENU,
    WM_LBUTTONDBLCLK, WM_LBUTTONDOWN, WM_LBUTTONUP, WM_RBUTTONDOWN, WM_RBUTTONUP, WM_USER,
};

use crate::tray_host::{self, ICONS};

/// „Ausgewählt“ (Linksklick) bei Programmen mit NOTIFYICON_VERSION_4.
const NIN_SELECT: u32 = WM_USER;

pub fn click(id: &str, button: &str) -> Result<(), String> {
    let icon = ICONS
        .lock()
        .map_err(|_| "Tray-Liste gesperrt".to_string())?
        .iter()
        .find(|i| i.key.id() == id)
        .cloned()
        .ok_or("Tray-Icon gibt es nicht mehr")?;
    let owner = tray_host::owner_of(&icon);
    // SAFETY: nur Prüfungen/Abfragen auf das Fenster des Programms.
    if !unsafe { IsWindow(Some(owner)) }.as_bool() {
        tray_host::notify_changed();
        return Err("Programm läuft nicht mehr".into());
    }
    if icon.callback_message == 0 {
        return Ok(()); // Icon ohne Rückruf – nichts zu tun
    }
    let mut point = POINT::default();
    let mut pid = 0u32;
    // SAFETY: Ausgabeplätze sind gültig.
    unsafe {
        let _ = GetCursorPos(&mut point);
        GetWindowThreadProcessId(owner, Some(&mut pid));
        // Das Programm darf gleich sein Fenster/Menü nach vorn holen.
        let _ = AllowSetForegroundWindow(pid);
    }
    let v4 = icon.version >= 4;
    let events: &[u32] = match (button, v4) {
        ("left", true) => &[WM_LBUTTONDOWN, WM_LBUTTONUP, NIN_SELECT],
        ("left", false) => &[WM_LBUTTONDOWN, WM_LBUTTONUP],
        ("right", true) => &[WM_RBUTTONDOWN, WM_RBUTTONUP, WM_CONTEXTMENU],
        ("right", false) => &[WM_RBUTTONDOWN, WM_RBUTTONUP],
        ("double", _) => &[WM_LBUTTONDBLCLK],
        (other, _) => return Err(format!("Unbekannter Klick: {other}")),
    };
    for &event in events {
        let (wparam, lparam) = if v4 {
            // Version 4: wParam = Mausposition, lParam = (Ereignis, Icon-ID)
            let xy = (point.x as u16 as usize) | ((point.y as u16 as usize) << 16);
            (xy, ((event & 0xFFFF) | ((icon.uid & 0xFFFF) << 16)) as isize)
        } else {
            (icon.uid as usize, event as isize)
        };
        // SAFETY: Nachricht an das Programmfenster; keine Zeiger.
        unsafe { PostMessageW(Some(owner), icon.callback_message, WPARAM(wparam), LPARAM(lparam)) }
            .map_err(|e| format!("Tray-Klick senden: {e}"))?;
    }
    Ok(())
}
