//! Beobachtet die Windows-Medienschnittstelle – nur über Ereignisse, ohne Polling.
//!
//! Ein eigener Thread wartet auf Signale ("andere App spielt jetzt", "neuer Titel",
//! "Pause gedrückt"), sammelt sie 60 ms lang und meldet dann den neuen Stand als
//! Ereignis `media-changed` an die Oberfläche.

use std::sync::mpsc::{Receiver, RecvTimeoutError, Sender, channel};
use std::sync::Mutex;
use std::time::Duration;

use tauri::{AppHandle, Emitter};
use windows::Foundation::TypedEventHandler;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionManager as Manager,
};
use windows::Win32::System::Com::{COINIT_MULTITHREADED, CoInitializeEx};

use crate::media_info::{self, MediaInfo};

pub const EVENT_NAME: &str = "media-changed";
/// So lange werden Signale gesammelt, bevor wir einmal neu lesen.
const DEBOUNCE: Duration = Duration::from_millis(60);

#[derive(Clone, Copy, PartialEq)]
enum Signal {
    /// Eine andere App ist jetzt "die" Wiedergabe.
    Session,
    /// Titel/Interpret/Cover geändert.
    Properties,
    /// Play/Pause oder Position geändert.
    State,
}

/// Die beobachtete Sitzung (für Play/Pause-Befehle) und der zuletzt gemeldete Stand.
static CURRENT: Mutex<Option<Session>> = Mutex::new(None);
static LAST: Mutex<Option<MediaInfo>> = Mutex::new(None);

pub fn start(app: AppHandle) {
    let spawned = std::thread::Builder::new().name("media-watcher".into()).spawn(move || {
        if let Err(err) = run(&app) {
            log::error!("Medien-Beobachter: {err}");
        }
    });
    if let Err(err) = spawned {
        log::error!("Medien-Beobachter starten: {err}");
    }
}

/// Aktueller Stand für die Oberfläche beim Start.
pub fn current() -> Option<MediaInfo> {
    LAST.lock().ok().and_then(|last| last.clone())
}

/// Play/Pause, weiter, zurück in der App, die gerade spielt.
pub fn control(action: &str) -> Result<(), String> {
    let session = CURRENT
        .lock()
        .map_err(|_| "Medien-Zustand gesperrt".to_string())?
        .clone()
        .ok_or("Gerade spielt nichts")?;
    let operation = match action {
        "toggle" => session.TryTogglePlayPauseAsync(),
        "next" => session.TrySkipNextAsync(),
        "previous" => session.TrySkipPreviousAsync(),
        other => return Err(format!("Unbekannte Medien-Aktion: {other}")),
    };
    match operation.and_then(|op| op.join()) {
        Ok(true) => Ok(()),
        Ok(false) => Err(format!("Die App hat \"{action}\" abgelehnt")),
        Err(err) => Err(format!("Medien-Aktion {action}: {err}")),
    }
}

fn run(app: &AppHandle) -> Result<(), String> {
    // SAFETY: COM für diesen Thread starten (WinRT braucht das); bleibt bis Programmende.
    unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }
        .ok()
        .map_err(|e| format!("COM starten: {e}"))?;
    let manager = Manager::RequestAsync()
        .and_then(|op| op.join())
        .map_err(|e| format!("Medienschnittstelle öffnen: {e}"))?;

    let (tx, rx) = channel();
    let on_session = tx.clone();
    manager
        .CurrentSessionChanged(&TypedEventHandler::new(move |_, _| {
            let _ = on_session.send(Signal::Session);
            Ok(())
        }))
        .map_err(|e| format!("Ereignis CurrentSessionChanged: {e}"))?;
    let on_sessions = tx.clone();
    manager
        .SessionsChanged(&TypedEventHandler::new(move |_, _| {
            let _ = on_sessions.send(Signal::Session);
            Ok(())
        }))
        .map_err(|e| format!("Ereignis SessionsChanged: {e}"))?;
    log::info!("Medien-Beobachter läuft");

    let mut watched = Watched::default();
    let mut cover: Option<String> = None;
    let _ = tx.send(Signal::Session);
    while let Some(signals) = next_batch(&rx) {
        if signals.contains(&Signal::Session) {
            watched = watched.switch_to(manager.GetCurrentSession().ok(), &tx);
        }
        if signals.iter().any(|s| matches!(s, Signal::Session | Signal::Properties)) {
            cover = watched.session.as_ref().and_then(|s| {
                media_info::read_cover(s).unwrap_or_else(|err| {
                    log::warn!("{err}");
                    None
                })
            });
        }
        publish(app, watched.session.as_ref(), &cover);
    }
    Ok(())
}

/// Wartet auf ein Signal und sammelt danach kurz weitere ein. `None` = Kanal zu.
fn next_batch(rx: &Receiver<Signal>) -> Option<Vec<Signal>> {
    let mut signals = vec![rx.recv().ok()?];
    loop {
        match rx.recv_timeout(DEBOUNCE) {
            Ok(signal) => signals.push(signal),
            Err(RecvTimeoutError::Timeout) => return Some(signals),
            Err(RecvTimeoutError::Disconnected) => return None,
        }
    }
}

/// Neuen Stand lesen und nur bei Änderung melden.
fn publish(app: &AppHandle, session: Option<&Session>, cover: &Option<String>) {
    let info = session.and_then(|s| match media_info::read(s) {
        Ok(mut info) => {
            info.cover = cover.clone();
            Some(info)
        }
        Err(err) if media_info::is_not_ready(&err) => {
            log::debug!("Medien-Infos noch nicht bereit");
            None
        }
        Err(err) => {
            log::warn!("Medien-Infos lesen: {err}");
            None
        }
    });
    let info = info.filter(|i| !i.title.is_empty()); // leere Sitzungen ignorieren
    if let Ok(mut current) = CURRENT.lock() {
        *current = session.cloned();
    }
    let Ok(mut last) = LAST.lock() else {
        log::error!("Medien-Zustand gesperrt");
        return;
    };
    if *last == info {
        return;
    }
    if last.as_ref().map(|l| (&l.title, &l.artist)) != info.as_ref().map(|i| (&i.title, &i.artist)) {
        match &info {
            Some(i) => log::info!("Wiedergabe: {} – {}", i.artist, i.title),
            None => log::info!("Wiedergabe: nichts"),
        }
    }
    *last = info.clone();
    drop(last);
    if let Err(err) = app.emit(EVENT_NAME, &info) {
        log::error!("Medien-Ereignis senden: {err}");
    }
}

/// Die Sitzung, deren Ereignisse wir gerade abonniert haben.
#[derive(Default)]
struct Watched {
    session: Option<Session>,
    tokens: Option<(i64, i64, i64)>,
}

impl Watched {
    /// Alte Abos lösen, neue Sitzung abonnieren.
    fn switch_to(self, next: Option<Session>, tx: &Sender<Signal>) -> Watched {
        if let (Some(old), Some((props, playback, timeline))) = (&self.session, self.tokens) {
            let _ = old.RemoveMediaPropertiesChanged(props);
            let _ = old.RemovePlaybackInfoChanged(playback);
            let _ = old.RemoveTimelinePropertiesChanged(timeline);
        }
        let Some(session) = next else {
            return Watched::default();
        };
        let tokens = subscribe(&session, tx)
            .inspect_err(|err| log::error!("Medien-Ereignisse abonnieren: {err}"))
            .ok();
        Watched { session: Some(session), tokens }
    }
}

fn subscribe(session: &Session, tx: &Sender<Signal>) -> windows::core::Result<(i64, i64, i64)> {
    let handler = |signal: Signal| {
        let tx = tx.clone();
        move || {
            let _ = tx.send(signal);
        }
    };
    let on_props = handler(Signal::Properties);
    let on_playback = handler(Signal::State);
    let on_timeline = handler(Signal::State);
    Ok((
        session.MediaPropertiesChanged(&TypedEventHandler::new(move |_, _| {
            on_props();
            Ok(())
        }))?,
        session.PlaybackInfoChanged(&TypedEventHandler::new(move |_, _| {
            on_playback();
            Ok(())
        }))?,
        session.TimelinePropertiesChanged(&TypedEventHandler::new(move |_, _| {
            on_timeline();
            Ok(())
        }))?,
    ))
}
