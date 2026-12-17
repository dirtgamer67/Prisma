//! Wächterprozess: holt die Taskleiste zurück, wenn Prisma endet oder abstürzt,
//! und hört auf die Notfall-Taste Strg+Alt+Umschalt+T.
//!
//! Ablauf:  prisma.exe ──startet──▶ prisma.exe --guard-launcher <pid>
//!                                     └─startet──▶ prisma.exe --guard <pid>   (Launcher endet sofort)
//! Durch den Zwischenschritt ist der Wächter kein "Kind" von Prisma mehr und
//! überlebt auch "Prozessstruktur beenden" im Task-Manager.

use std::io::Write;
use std::os::windows::process::CommandExt;
use std::process::{Command, Stdio};

use windows::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows::Win32::System::SystemInformation::GetLocalTime;
use windows::Win32::System::Threading::{
    OpenProcess, TerminateProcess, WaitForSingleObject, INFINITE, PROCESS_SYNCHRONIZE, PROCESS_TERMINATE,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{RegisterHotKey, MOD_ALT, MOD_CONTROL, MOD_NOREPEAT, MOD_SHIFT};
use windows::Win32::UI::WindowsAndMessaging::{MsgWaitForMultipleObjects, PeekMessageW, MSG, PM_REMOVE, QS_ALLINPUT, WM_HOTKEY};

use crate::{paths, taskbar};

const DETACHED_PROCESS: u32 = 0x0000_0008;
const CREATE_NEW_PROCESS_GROUP: u32 = 0x0000_0200;
const CREATE_BREAKAWAY_FROM_JOB: u32 = 0x0100_0000;
const CREATE_NO_WINDOW: u32 = 0x0800_0000;
/// So oft startet Prisma einen gestorbenen Wächter neu.
const MAX_RESTARTS: u32 = 5;

// ───────────────────────── Seite des Docks ─────────────────────────

/// Startet den Wächter und passt auf, dass er am Leben bleibt.
pub fn start() {
    std::thread::Builder::new()
        .name("guard-watch".into())
        .spawn(|| {
            for attempt in 0..=MAX_RESTARTS {
                match spawn_guard() {
                    Ok(pid) => {
                        log::info!("Wächter läuft (PID {pid})");
                        wait_for_exit(pid);
                        log::warn!("Wächter wurde beendet");
                    }
                    Err(err) => log::error!("Wächter starten (Versuch {}): {err}", attempt + 1),
                }
            }
            log::error!("Wächter {MAX_RESTARTS}-mal neu gestartet, gebe auf");
        })
        .map(|_| ())
        .unwrap_or_else(|err| log::error!("Wächter-Thread nicht startbar: {err}"));
}

fn spawn_guard() -> Result<u32, String> {
    let exe = std::env::current_exe().map_err(|e| format!("eigener Pfad unbekannt: {e}"))?;
    let output = Command::new(exe)
        .args(["--guard-launcher", &std::process::id().to_string()])
        .stdout(Stdio::piped())
        .creation_flags(CREATE_NO_WINDOW)
        .output()
        .map_err(|e| format!("Launcher: {e}"))?;
    let text = String::from_utf8_lossy(&output.stdout);
    text.trim().parse::<u32>().map_err(|_| format!("Launcher meldete keine PID: {text:?}"))
}

fn wait_for_exit(pid: u32) {
    // SAFETY: Handle wird nach dem Warten geschlossen.
    unsafe {
        match OpenProcess(PROCESS_SYNCHRONIZE, false, pid) {
            Ok(handle) => {
                WaitForSingleObject(handle, INFINITE);
                let _ = CloseHandle(handle);
            }
            Err(err) => log::error!("Wächter {pid} nicht beobachtbar: {err}"),
        }
    }
}

// ───────────────────────── Zwischenschritt ─────────────────────────

/// `--guard-launcher <pid>`: startet den Wächter losgelöst und meldet seine PID.
pub fn run_launcher(args: &[String]) {
    let Some(pid) = args.first() else { return };
    let Ok(exe) = std::env::current_exe() else { return };
    let spawn = |flags| Command::new(&exe).args(["--guard", pid]).creation_flags(flags).spawn();
    let base = DETACHED_PROCESS | CREATE_NEW_PROCESS_GROUP | CREATE_NO_WINDOW;
    // Aus einem "Job" ausbrechen, falls erlaubt – sonst normal starten.
    match spawn(base | CREATE_BREAKAWAY_FROM_JOB).or_else(|_| spawn(base)) {
        Ok(child) => print!("{}", child.id()),
        Err(err) => guard_log(&format!("Launcher: Wächter nicht startbar: {err}")),
    }
}

// ───────────────────────── Der Wächter selbst ─────────────────────────

/// `--guard <pid>`: wartet, bis Prisma endet oder die Notfall-Taste kommt.
pub fn run_guard(args: &[String]) {
    let Some(pid) = args.first().and_then(|p| p.parse::<u32>().ok()) else {
        guard_log("Wächter ohne gültige PID gestartet");
        return;
    };
    // SAFETY: Handle lebt bis zum Ende dieser Funktion.
    let process = match unsafe { OpenProcess(PROCESS_SYNCHRONIZE | PROCESS_TERMINATE, false, pid) } {
        Ok(handle) => handle,
        Err(err) => {
            guard_log(&format!("Prisma ({pid}) nicht gefunden: {err} – hole Taskleiste zurück"));
            restore_taskbar();
            return;
        }
    };
    guard_log(&format!("Wächter bewacht Prisma (PID {pid})"));

    // Notfall-Taste: Strg+Alt+Umschalt+T
    // SAFETY: Thread-Hotkey ohne Fenster; WM_HOTKEY kommt in unsere Nachrichtenschlange.
    if let Err(err) = unsafe { RegisterHotKey(None, 1, MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT, u32::from(b'T')) } {
        guard_log(&format!("Notfall-Taste nicht verfügbar (schon belegt?): {err}"));
    }

    wait_loop(process);
    // SAFETY: Handle stammt von OpenProcess.
    unsafe {
        let _ = CloseHandle(process);
    }
}

fn wait_loop(process: HANDLE) {
    let mut msg = MSG::default();
    loop {
        // SAFETY: wartet auf Prozessende ODER eine Nachricht – ohne CPU zu verbrauchen.
        let result = unsafe { MsgWaitForMultipleObjects(Some(&[process]), false, INFINITE, QS_ALLINPUT) };
        if result == WAIT_OBJECT_0 {
            guard_log("Prisma wurde beendet – hole Taskleiste zurück");
            restore_taskbar();
            return;
        }
        if result.0 == WAIT_OBJECT_0.0 + 1 {
            // SAFETY: Nachrichten dieses Threads abholen.
            while unsafe { PeekMessageW(&mut msg, None, 0, 0, PM_REMOVE) }.as_bool() {
                if msg.message == WM_HOTKEY {
                    guard_log("Notfall-Taste gedrückt – Taskleiste zurück, Prisma wird beendet");
                    restore_taskbar();
                    // SAFETY: beendet nur den bewachten Prisma-Prozess.
                    if let Err(err) = unsafe { TerminateProcess(process, 1) } {
                        guard_log(&format!("Prisma beenden fehlgeschlagen: {err}"));
                    }
                    return;
                }
            }
            continue;
        }
        guard_log(&format!("Warten fehlgeschlagen ({result:?}) – hole Taskleiste zurück"));
        restore_taskbar();
        return;
    }
}

fn restore_taskbar() {
    match taskbar::restore() {
        Ok(()) => guard_log("Taskleiste ist zurück"),
        Err(err) => guard_log(&format!("FEHLER beim Zurückholen der Taskleiste: {err}")),
    }
}

/// Der Wächter hat kein Tauri, deshalb ein eigenes, einfaches Log: logs\guard.log
fn guard_log(message: &str) {
    // SAFETY: liest nur die Uhrzeit.
    let t = unsafe { GetLocalTime() };
    let line = format!(
        "[{:04}-{:02}-{:02}][{:02}:{:02}:{:02}] {message}\n",
        t.wYear, t.wMonth, t.wDay, t.wHour, t.wMinute, t.wSecond
    );
    let dir = paths::logs_dir();
    let write = std::fs::create_dir_all(&dir).and_then(|_| {
        std::fs::OpenOptions::new().create(true).append(true).open(dir.join("guard.log"))?.write_all(line.as_bytes())
    });
    if let Err(err) = write {
        eprintln!("guard.log nicht schreibbar: {err} – {message}");
    }
}
