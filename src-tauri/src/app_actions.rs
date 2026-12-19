//! Was beim Klicken passiert: starten, nach vorne holen, minimieren, beenden.

use std::path::Path;

use windows::Win32::Foundation::{LPARAM, WPARAM};
use windows::Win32::UI::Input::KeyboardAndMouse::{
    SendInput, INPUT, INPUT_0, INPUT_KEYBOARD, KEYBDINPUT, KEYBD_EVENT_FLAGS, KEYEVENTF_KEYUP, VIRTUAL_KEY, VK_LWIN, VK_MENU,
};
use windows::Win32::UI::Shell::ShellExecuteW;
use windows::Win32::UI::WindowsAndMessaging::{
    IsIconic, PostMessageW, SetForegroundWindow, ShowWindow, SW_MINIMIZE, SW_RESTORE, SW_SHOWNORMAL, WM_CLOSE,
};
use windows::core::{w, PCWSTR};

use crate::win32::{from_raw, to_wide};

#[derive(Debug, PartialEq)]
pub enum Activation {
    Launched,
    Focused,
    Minimized,
}

/// Klick auf ein Dock-Icon:
/// - läuft nicht → starten
/// - läuft und ist vorne → minimieren
/// - läuft, ist aber hinten oder minimiert → nach vorne holen
pub fn activate(path: &str, windows: &[isize], last_foreground: Option<isize>) -> Result<Activation, String> {
    let Some(&front) = windows.first() else {
        launch(path)?;
        return Ok(Activation::Launched);
    };
    if let Some(foreground) = last_foreground.filter(|fg| windows.contains(fg)) {
        // SAFETY: IsIconic verträgt auch ungültige Handles.
        if !unsafe { IsIconic(from_raw(foreground)) }.as_bool() {
            minimize_all(windows);
            return Ok(Activation::Minimized);
        }
    }
    bring_to_front(front)?;
    Ok(Activation::Focused)
}

pub fn launch(path: &str) -> Result<(), String> {
    let file = to_wide(path);
    // Apps aus „Alle Apps“ (shell:AppsFolder\…) haben keinen Ordner – ein falscher Arbeitsordner
    // ließe ShellExecute scheitern.
    let dir = if path.starts_with(crate::apps_folder::PREFIX) { None } else { Path::new(path).parent().map(|d| to_wide(&d.to_string_lossy())) };
    let dir_ptr = dir.as_ref().map_or(PCWSTR::null(), |d| PCWSTR(d.as_ptr()));
    // SAFETY: Alle Texte sind nullterminiert und leben bis nach dem Aufruf.
    let result = unsafe { ShellExecuteW(None, w!("open"), PCWSTR(file.as_ptr()), PCWSTR::null(), dir_ptr, SW_SHOWNORMAL) };
    let code = result.0 as isize;
    if code <= 32 {
        return Err(format!("{path} konnte nicht gestartet werden (Fehlercode {code})"));
    }
    log::info!("Gestartet: {path}");
    Ok(())
}

/// Eine Windows-Adresse öffnen (z. B. „ms-settings:sound“), ohne Arbeitsordner.
pub fn open_uri(uri: &str) -> Result<(), String> {
    let file = to_wide(uri);
    // SAFETY: Text ist nullterminiert und lebt bis nach dem Aufruf.
    let result = unsafe { ShellExecuteW(None, w!("open"), PCWSTR(file.as_ptr()), PCWSTR::null(), PCWSTR::null(), SW_SHOWNORMAL) };
    if result.0 as isize <= 32 {
        return Err(format!("{uri} ließ sich nicht öffnen (Fehlercode {})", result.0 as isize));
    }
    Ok(())
}

pub fn bring_to_front(raw: isize) -> Result<(), String> {
    let hwnd = from_raw(raw);
    // SAFETY: Fenster-Aufrufe vertragen ungültige Handles (liefern dann false).
    unsafe {
        if IsIconic(hwnd).as_bool() {
            let _ = ShowWindow(hwnd, SW_RESTORE);
        }
        if SetForegroundWindow(hwnd).as_bool() {
            return Ok(());
        }
        // Windows lässt Programme nur dann ein anderes Fenster nach vorne holen,
        // wenn sie gerade selbst "dran" sind. Ein kurzer Alt-Druck hebt die Sperre auf.
        tap_key(VK_MENU);
        if SetForegroundWindow(hwnd).as_bool() {
            Ok(())
        } else {
            Err(format!("Fenster {raw:#x} ließ sich nicht nach vorne holen"))
        }
    }
}

pub fn minimize_all(windows: &[isize]) {
    for &raw in windows {
        // SAFETY: siehe oben.
        unsafe {
            let _ = ShowWindow(from_raw(raw), SW_MINIMIZE);
        }
    }
}

/// Bittet alle Fenster höflich, sich zu schließen (wie das X oben rechts).
/// Die App darf noch nachfragen, z. B. "Änderungen speichern?".
pub fn close_all(windows: &[isize]) -> Result<(), String> {
    let mut errors = Vec::new();
    for &raw in windows {
        // SAFETY: PostMessage an ein evtl. schon geschlossenes Fenster liefert nur einen Fehler.
        if let Err(err) = unsafe { PostMessageW(Some(from_raw(raw)), WM_CLOSE, WPARAM(0), LPARAM(0)) } {
            errors.push(format!("{raw:#x}: {err}"));
        }
    }
    if errors.is_empty() { Ok(()) } else { Err(format!("Schließen fehlgeschlagen: {}", errors.join(", "))) }
}

/// Öffnet das Startmenü (wie ein Druck auf die Windows-Taste).
pub fn open_start_menu() {
    tap_key(VK_LWIN);
}

/// Drückt eine Taste kurz (runter + hoch).
fn tap_key(vk: VIRTUAL_KEY) {
    let key = |flags: KEYBD_EVENT_FLAGS| INPUT {
        r#type: INPUT_KEYBOARD,
        Anonymous: INPUT_0 { ki: KEYBDINPUT { wVk: vk, dwFlags: flags, ..Default::default() } },
    };
    let inputs = [key(KEYBD_EVENT_FLAGS(0)), key(KEYEVENTF_KEYUP)];
    // SAFETY: Array und Größe passen zusammen.
    let sent = unsafe { SendInput(&inputs, std::mem::size_of::<INPUT>() as i32) };
    if sent != inputs.len() as u32 {
        log::warn!("SendInput hat nur {sent} von {} Eingaben gesendet", inputs.len());
    }
}

/// Explorer öffnen und die Datei darin markieren („Dateispeicherort öffnen“).
pub fn show_in_folder(path: &str) -> Result<(), String> {
    if !Path::new(path).exists() {
        return Err(format!("{path} gibt es nicht"));
    }
    let args = to_wide(&format!("/select,\"{path}\""));
    // SAFETY: Alle Texte sind nullterminiert und leben bis nach dem Aufruf.
    let result = unsafe { ShellExecuteW(None, w!("open"), w!("explorer.exe"), PCWSTR(args.as_ptr()), PCWSTR::null(), SW_SHOWNORMAL) };
    let code = result.0 as isize;
    if code <= 32 {
        return Err(format!("Explorer für {path} nicht geöffnet (Fehlercode {code})"));
    }
    Ok(())
}
