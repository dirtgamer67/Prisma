//! Jarvis (Sprachassistent des Nutzers, eigenes Python-Programm in `Dokumente\Jarvis`) im Dock.
//! Prisma lauscht nur auf 127.0.0.1:47814. Jarvis verbindet sich von selbst (Modul `jarvis_prisma.py`),
//! meldet sich mit dem Schlüssel aus `%APPDATA%\prisma\jarvis.token` und schickt dann, was er sonst
//! in seinem Fenster zeigt → Ereignisse `jarvis-event` / `jarvis-connected` an die Oberfläche.
//! Läuft Jarvis nicht, startet ein Klick auf die Kugel im Dock ihn im Hintergrund (`--prisma`).

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};
use std::io::{BufRead, BufReader, Read, Write};
use std::net::{TcpListener, TcpStream};
use std::os::windows::process::CommandExt;
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

use serde::Serialize;
use tauri::{AppHandle, Emitter};

use crate::jarvis_protocol::{action_line, is_hello, parse_event, JarvisEvent, MAX_LINE};

const ADDRESS: &str = "127.0.0.1:47814";
/// So lange darf Jarvis für seine erste Zeile brauchen.
const HELLO_TIMEOUT: Duration = Duration::from_secs(5);
/// Nach einem Start nicht gleich nochmal starten (Jarvis lädt seine Modelle ein paar Sekunden).
const START_GUARD: Duration = Duration::from_secs(45);
const CREATE_NO_WINDOW: u32 = 0x0800_0000;

static TOKEN: OnceLock<String> = OnceLock::new();
static ENABLED: AtomicBool = AtomicBool::new(false);
/// Schreib-Ende der aktuellen Verbindung (Nummer, Strom) – die Nummer erkennt alte Verbindungen.
static LINK: Mutex<Option<(u64, TcpStream)>> = Mutex::new(None);
static NEXT_ID: AtomicU64 = AtomicU64::new(1);
static LAST_START: Mutex<Option<Instant>> = Mutex::new(None);

#[derive(Serialize)]
pub struct JarvisStatus {
    /// Jarvis ist installiert und im Dock eingeschaltet.
    available: bool,
    connected: bool,
}

/// Ordner von Jarvis: `Dokumente\Jarvis`.
pub fn folder() -> Option<PathBuf> {
    crate::search_index::documents_dir().map(|dir| dir.join("Jarvis"))
}

fn installed() -> bool {
    folder().is_some_and(|dir| dir.join("jarvis.py").is_file())
}

/// Beim Start von Prisma: Schlüssel ablegen und auf Jarvis warten (eigener Thread, blockiert in `accept`).
pub fn start(app: &AppHandle, enabled: bool) {
    if !enabled || !installed() {
        return;
    }
    let token = TOKEN.get_or_init(new_token);
    if let Err(err) = std::fs::write(crate::paths::prisma_dir().join("jarvis.token"), token) {
        log::error!("Jarvis-Schlüssel speichern: {err}");
        return;
    }
    let listener = match TcpListener::bind(ADDRESS) {
        Ok(listener) => listener,
        Err(err) => return log::error!("Jarvis-Verbindung {ADDRESS}: {err}"),
    };
    ENABLED.store(true, Ordering::Relaxed);
    let app = app.clone();
    let spawned = std::thread::Builder::new().name("jarvis-link".into()).spawn(move || {
        for stream in listener.incoming() {
            match stream {
                Ok(stream) => {
                    let app = app.clone();
                    if let Err(err) = std::thread::Builder::new().name("jarvis-client".into()).spawn(move || serve(&app, stream)) {
                        log::error!("Jarvis-Verbindung annehmen: {err}");
                    }
                }
                Err(err) => log::warn!("Jarvis-Verbindung: {err}"),
            }
        }
    });
    if let Err(err) = spawned {
        log::error!("Jarvis-Thread: {err}");
    }
}

/// Zufälliger Schlüssel (128 Bit aus der Zufallsquelle von Windows, die `RandomState` nutzt).
fn new_token() -> String {
    let part = || {
        let mut hasher = RandomState::new().build_hasher();
        hasher.write_u128(Instant::now().elapsed().as_nanos() ^ u128::from(std::process::id()));
        hasher.finish()
    };
    format!("{:016x}{:016x}", part(), part())
}

/// Eine Verbindung: erst der Schlüssel, dann Meldungen bis zum Ende.
fn serve(app: &AppHandle, stream: TcpStream) {
    let Some(token) = TOKEN.get() else { return };
    let Ok(writer) = stream.try_clone() else { return };
    let mut reader = BufReader::new(stream);
    if reader.get_ref().set_read_timeout(Some(HELLO_TIMEOUT)).is_err() {
        return;
    }
    match read_line(&mut reader) {
        Some(line) if is_hello(&line, token) => {}
        _ => return log::warn!("Jarvis-Verbindung ohne gültigen Schlüssel abgelehnt"),
    }
    if reader.get_ref().set_read_timeout(None).is_err() {
        return;
    }
    let id = NEXT_ID.fetch_add(1, Ordering::Relaxed);
    if let Ok(mut link) = LINK.lock() {
        *link = Some((id, writer));
    }
    log::info!("Jarvis verbunden");
    emit_connected(app, true);
    while let Some(line) = read_line(&mut reader) {
        if let Some(event) = parse_event(&line) {
            emit(app, &event);
        }
    }
    let ours = LINK.lock().map(|mut link| {
        let ours = link.as_ref().is_some_and(|(current, _)| *current == id);
        if ours {
            *link = None;
        }
        ours
    });
    if ours.unwrap_or(false) {
        log::info!("Jarvis getrennt");
        emit_connected(app, false);
    }
}

/// Eine Zeile (ohne Zeilenende); None = Verbindung zu oder Zeile zu lang.
fn read_line(reader: &mut BufReader<TcpStream>) -> Option<String> {
    let mut line = String::new();
    let read = reader.by_ref().take(MAX_LINE as u64).read_line(&mut line).ok()?;
    if read == 0 || !line.ends_with('\n') {
        return None;
    }
    Some(line.trim_end().to_string())
}

fn emit(app: &AppHandle, event: &JarvisEvent) {
    if let Err(err) = app.emit("jarvis-event", event) {
        log::error!("Jarvis-Meldung weitergeben: {err}");
    }
}

fn emit_connected(app: &AppHandle, connected: bool) {
    if let Err(err) = app.emit("jarvis-connected", connected) {
        log::error!("Jarvis-Status weitergeben: {err}");
    }
}

fn connected() -> bool {
    LINK.lock().map(|link| link.is_some()).unwrap_or(false)
}

/// Nicht vom Start-Zeitpunkt abhängig: Das Dock fragt oft, bevor `start` gelaufen ist – dann
/// stünde dort für immer „nicht da“. Darum direkt aus Einstellung + Ordner.
#[tauri::command]
pub fn jarvis_status(state: tauri::State<'_, crate::state::AppState>) -> JarvisStatus {
    let enabled = crate::state::lock(&state.settings, "Einstellungen").jarvis;
    JarvisStatus { available: enabled && installed(), connected: connected() }
}

/// Aktion von der Kugel im Dock. Läuft Jarvis nicht, starten Klick und „Fenster“ ihn.
#[tauri::command]
pub fn jarvis_action(app: AppHandle, action: String, yes: Option<bool>, text: Option<String>) -> Result<(), String> {
    if !ENABLED.load(Ordering::Relaxed) {
        return Err("Jarvis ist nicht eingerichtet".into());
    }
    let line = action_line(&action, yes, text.as_deref()).ok_or_else(|| format!("Ungültige Jarvis-Aktion oder Eingabe: {action}"))?;
    let sent = LINK.lock().ok().and_then(|mut link| link.as_mut().map(|(_, stream)| stream.write_all(line.as_bytes())));
    match sent {
        Some(Ok(())) => Ok(()),
        Some(Err(err)) => Err(format!("An Jarvis senden: {err}")).inspect_err(|e| log::error!("{e}")),
        None if action == "klick" || action == "fenster" => launch(&app),
        None if action == "schluessel" => Err("Jarvis läuft gerade nicht – starte ihn erst über die Kugel im Dock".into()),
        None if action == "senden" => {
            launch(&app)?;
            Err("Jarvis startet gerade – gleich nochmal schicken".into())
        }
        None => Ok(()), // nichts zu stoppen oder zu beantworten
    }
}

/// Jarvis im Hintergrund starten (ohne Konsolenfenster, sein eigenes Fenster bleibt versteckt).
/// pythonw.exe suchen: erst im PATH, dann am Standard-Ort der Python-Installation (gleich nach der
/// Einrichtung kennt Prismas eigener PATH ein frisch installiertes Python noch nicht).
fn pythonw() -> std::path::PathBuf {
    let in_path = std::env::var_os("PATH")
        .into_iter()
        .flat_map(|paths| std::env::split_paths(&paths).collect::<Vec<_>>())
        .map(|dir| dir.join("pythonw.exe"))
        .find(|exe| exe.is_file() && !exe.to_string_lossy().contains("WindowsApps")); // Store-Platzhalter
    in_path
        .or_else(|| {
            let base = std::path::PathBuf::from(std::env::var_os("LOCALAPPDATA")?).join("Programs").join("Python");
            let mut found: Vec<_> = std::fs::read_dir(base)
                .ok()?
                .flatten()
                .map(|entry| entry.path().join("pythonw.exe"))
                .filter(|exe| exe.is_file())
                .collect();
            found.sort(); // Python312 < Python313 → neueste zuletzt
            found.pop()
        })
        .unwrap_or_else(|| "pythonw".into())
}

fn launch(app: &AppHandle) -> Result<(), String> {
    {
        let mut last = LAST_START.lock().map_err(|_| "Jarvis-Start gesperrt".to_string())?;
        if last.is_some_and(|at| at.elapsed() < START_GUARD) {
            return Ok(()); // startet gerade schon
        }
        *last = Some(Instant::now());
    }
    let dir = folder().ok_or("Ordner von Jarvis nicht gefunden")?;
    std::process::Command::new(pythonw())
        .arg("jarvis.py")
        .arg("--prisma")
        .current_dir(&dir)
        .creation_flags(CREATE_NO_WINDOW)
        .spawn()
        .map_err(|e| format!("Jarvis starten (pythonw): {e}"))
        .inspect_err(|e| log::error!("{e}"))?;
    log::info!("Jarvis gestartet");
    emit(app, &JarvisEvent { name: "zustand".into(), args: vec!["startet".into(), "Jarvis startet …".into()] });
    Ok(())
}
