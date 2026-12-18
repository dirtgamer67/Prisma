//! Beobachtet die Windows-Medienschnittstelle – nur über Ereignisse, ohne Polling.
//!
//! Ein eigener Thread wartet auf Signale ("andere App spielt jetzt", "neuer Titel",
//! "Pause gedrückt", "Firefox-Erweiterung meldet sich"), sammelt sie 60 ms lang,
//! führt beide Quellen zusammen (media_merge.rs) und meldet den neuen Stand als
//! Ereignis `media-changed` – aber nur, wenn sich wirklich etwas geändert hat.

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

use crate::bridge;
use crate::media_info::{self, MediaInfo};
use crate::media_merge::{self, EXTENSION_SOURCE};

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
    /// Die Firefox-Erweiterung hat etwas gemeldet.
    Extension,
}

/// Die beobachtete Sitzung (für Play/Pause-Befehle) und der zuletzt gemeldete Stand.
static CURRENT: Mutex<Option<Session>> = Mutex::new(None);
static LAST: Mutex<Option<MediaInfo>> = Mutex::new(None);

pub fn start(app: AppHandle) {
    let (tx, rx) = channel();
    let from_extension = tx.clone();
    bridge::start(move || {
        let _ = from_extension.send(Signal::Extension);
    });
    let spawned = std::thread::Builder::new().name("media-watcher".into()).spawn(move || {
        if let Err(err) = run(&app, tx, rx) {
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
    let from_extension = LAST.lock().ok().and_then(|l| l.as_ref().map(|i| i.source == EXTENSION_SOURCE));
    if from_extension == Some(true) {
        return bridge::send_command(action);
    }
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

/// An eine Stelle spulen (ms ab Liedanfang) – über die Erweiterung oder Windows.
pub fn seek(position_ms: u64) -> Result<(), String> {
    let from_extension = LAST.lock().ok().and_then(|l| l.as_ref().map(|i| i.source == EXTENSION_SOURCE));
    if from_extension == Some(true) {
        return bridge::send_seek(position_ms);
    }
    let session = CURRENT
        .lock()
        .map_err(|_| "Medien-Zustand gesperrt".to_string())?
        .clone()
        .ok_or("Gerade spielt nichts")?;
    // Windows rechnet in 100-ns-Schritten.
    let ticks = i64::try_from(position_ms).unwrap_or(i64::MAX / 10_000).saturating_mul(10_000);
    match session.TryChangePlaybackPositionAsync(ticks).and_then(|op| op.join()) {
        Ok(true) => Ok(()),
        Ok(false) => Err("Die App lässt sich nicht spulen".into()),
        Err(err) => Err(format!("Spulen: {err}")),
    }
}

fn run(app: &AppHandle, tx: Sender<Signal>, rx: Receiver<Signal>) -> Result<(), String> {
    // SAFETY: COM für diesen Thread starten (WinRT braucht das); bleibt bis Programmende.
    unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) }
        .ok()
        .map_err(|e| format!("COM starten: {e}"))?;
    let manager = Manager::RequestAsync()
        .and_then(|op| op.join())
        .map_err(|e| format!("Medienschnittstelle öffnen: {e}"))?;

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
    let mut from_windows: Option<MediaInfo> = None;
    let _ = tx.send(Signal::Session);
    // Solange die Erweiterung einen Stand hat, nach dessen Ablauf einmal neu prüfen.
    while let Some(signals) = next_batch(&rx, bridge::time_until_stale()) {
        if signals.contains(&Signal::Session) {
            watched = watched.switch_to(manager.GetCurrentSession().ok(), &tx);
            if let Ok(mut current) = CURRENT.lock() {
                current.clone_from(&watched.session);
            }
        }
        if signals.iter().any(|s| matches!(s, Signal::Session | Signal::Properties)) {
            cover = watched.session.as_ref().and_then(|s| {
                media_info::read_cover(s).unwrap_or_else(|err| {
                    log::warn!("{err}");
                    None
                })
            });
        }
        if signals.iter().any(|s| *s != Signal::Extension) {
            from_windows = read_windows(watched.session.as_ref(), &cover);
        }
        let info = media_merge::merge(from_windows.clone(), bridge::active_track().as_ref());
        publish(app, info);
    }
    Ok(())
}

/// Wartet auf ein Signal (höchstens `timeout`) und sammelt danach kurz weitere ein.
/// Leere Liste = Zeit abgelaufen; `None` = Kanal zu.
fn next_batch(rx: &Receiver<Signal>, timeout: Option<Duration>) -> Option<Vec<Signal>> {
    let first = match timeout {
        Some(timeout) => match rx.recv_timeout(timeout + DEBOUNCE) {
            Ok(signal) => signal,
            Err(RecvTimeoutError::Timeout) => return Some(Vec::new()),
            Err(RecvTimeoutError::Disconnected) => return None,
        },
        None => rx.recv().ok()?,
    };
    let mut signals = vec![first];
    loop {
        match rx.recv_timeout(DEBOUNCE) {
            Ok(signal) => signals.push(signal),
            Err(RecvTimeoutError::Timeout) => return Some(signals),
            Err(RecvTimeoutError::Disconnected) => return None,
        }
    }
}

/// Stand der Windows-Medienschnittstelle lesen (leere Sitzungen zählen als nichts).
fn read_windows(session: Option<&Session>, cover: &Option<String>) -> Option<MediaInfo> {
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
    info.filter(|i| !i.title.is_empty())
}

/// Sehr lange Namen fürs Log kürzen.
fn short(text: &str) -> String {
    const MAX: usize = 60;
    if text.chars().count() <= MAX { text.to_string() } else { format!("{}…", text.chars().take(MAX).collect::<String>()) }
}

/// Neuen Stand nur melden, wenn er sich von dem unterscheidet, was die Oberfläche
/// ohnehin selbst weiterrechnet (sonst kämen 4 Meldungen pro Sekunde an).
fn publish(app: &AppHandle, info: Option<MediaInfo>) {
    let Ok(mut last) = LAST.lock() else {
        log::error!("Medien-Zustand gesperrt");
        return;
    };
    if !media_merge::is_significant(last.as_ref(), info.as_ref()) {
        return;
    }
    if last.as_ref().map(|l| (&l.title, &l.artist)) != info.as_ref().map(|i| (&i.title, &i.artist)) {
        match &info {
            Some(i) => log::info!("Wiedergabe: {} – {} [{}]", short(&i.artist), i.title, i.source),
            None => log::info!("Wiedergabe: nichts"),
        }
    }
    let source_changed = last.as_ref().map(|l| &l.source) != info.as_ref().map(|i| &i.source);
    if source_changed && let Some(i) = &info {
        log::info!("Medien-Quelle jetzt: {} ({}, Video-ID {})", i.source, if i.playing { "spielt" } else { "pausiert" }, i.video_id.as_deref().unwrap_or("–"));
    }
    *last = info.clone();
    drop(last);
    crate::audio_capture::set_playing(app, info.as_ref().is_some_and(|i| i.playing));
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
