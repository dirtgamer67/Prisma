//! Ein/Aus-Knopf im Startmenü: Sperren, Abmelden, Neu starten, Herunterfahren.
//! Nur auf Klick des Nutzers; feste Aktionen, keine beliebigen Befehle.

use std::os::windows::process::CommandExt;
use std::process::Command;

use windows::Win32::System::Shutdown::LockWorkStation;

/// Kein Konsolenfenster für shutdown.exe aufblitzen lassen.
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

pub fn run(action: &str) -> Result<(), String> {
    log::info!("Ein/Aus: {action}");
    let args: &[&str] = match action {
        "lock" => {
            // SAFETY: einfacher Aufruf ohne Zeiger.
            return unsafe { LockWorkStation() }.map_err(|e| format!("Sperren: {e}"));
        }
        "signout" => &["/l"],
        "restart" => &["/r", "/t", "0"],
        "shutdown" => &["/s", "/t", "0"],
        other => return Err(format!("Unbekannte Ein/Aus-Aktion: {other}")),
    };
    Command::new("shutdown.exe")
        .args(args)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map(|_| ())
        .map_err(|e| format!("{action}: {e}"))
}
