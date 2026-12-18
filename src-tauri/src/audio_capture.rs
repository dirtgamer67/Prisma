//! Musik mithören: Windows-Loopback („was gerade aus den Lautsprechern kommt“) über cpal,
//! daraus Bass/Mitten/Höhen (audio_meter.rs) ~30-mal pro Sekunde als Ereignis `audio-levels`.
//! Nichts wird gespeichert oder verschickt – der Ton wird nur zu drei Zahlen verrechnet.
//! Zwei Gründe zum Mithören, gemessen wird nur, solange einer gilt:
//! - Musik-Modus sichtbar (wallpaper::set_visible) → an das Video-Fenster
//! - Visualizer im Dock: Musik spielt, Spielmodus aus, `"visualizer"` an → an das Dock

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::mpsc::{Receiver, SyncSender, sync_channel};

use cpal::traits::{DeviceTrait, HostTrait, StreamTrait};
use cpal::{SampleFormat, Stream};
use tauri::{AppHandle, Emitter};

use crate::audio_meter::{Levels, Meter};

pub const LEVELS_EVENT: &str = "audio-levels";

enum Message {
    Levels(Levels),
    Stop,
}

/// Läuft die Messung? Dann steht hier der Weg zum Mess-Thread.
static RUNNING: Mutex<Option<SyncSender<Message>>> = Mutex::new(None);

static SCENE: AtomicBool = AtomicBool::new(false);
static DOCK_ENABLED: AtomicBool = AtomicBool::new(false);
static PLAYING: AtomicBool = AtomicBool::new(false);
static GAME_MODE: AtomicBool = AtomicBool::new(false);

/// Visualizer im Dock erlaubt? (settings.json `visualizer`, beim Start gesetzt)
pub fn set_dock_enabled(app: &AppHandle, on: bool) {
    DOCK_ENABLED.store(on, Ordering::SeqCst);
    update(app);
}
/// Musik-Modus zu sehen?
pub fn set_scene(app: &AppHandle, on: bool) {
    SCENE.store(on, Ordering::SeqCst);
    update(app);
}
/// Spielt gerade Musik? (bei jeder Medien-Meldung)
pub fn set_playing(app: &AppHandle, on: bool) {
    PLAYING.store(on, Ordering::SeqCst);
    update(app);
}
/// Vollbild-Spiel → kein Visualizer (Dock ist ohnehin weg).
pub fn set_game_mode(app: &AppHandle, on: bool) {
    GAME_MODE.store(on, Ordering::SeqCst);
    update(app);
}

fn dock_wants() -> bool {
    DOCK_ENABLED.load(Ordering::SeqCst) && PLAYING.load(Ordering::SeqCst) && !GAME_MODE.load(Ordering::SeqCst)
}

fn update(app: &AppHandle) {
    set_active(app, SCENE.load(Ordering::SeqCst) || dock_wants());
}

/// Messung starten oder beenden (mehrfaches Starten/Beenden schadet nicht).
fn set_active(app: &AppHandle, active: bool) {
    let Ok(mut running) = RUNNING.lock() else {
        log::error!("Musik-Pegel: Zustand gesperrt");
        return;
    };
    if active == running.is_some() {
        return;
    }
    if let Some(sender) = running.take() {
        let _ = sender.send(Message::Stop); // Thread ist evtl. schon weg – dann ist nichts zu tun
        return;
    }
    let (sender, receiver) = sync_channel(8);
    let app = app.clone();
    let for_stream = sender.clone();
    match std::thread::Builder::new().name("audio-levels".into()).spawn(move || run(&app, for_stream, receiver)) {
        Ok(_) => *running = Some(sender),
        Err(err) => log::error!("Musik-Pegel: Thread nicht gestartet: {err}"),
    }
}

fn run(app: &AppHandle, sender: SyncSender<Message>, receiver: Receiver<Message>) {
    // Der Stream muss in diesem Thread leben (er ist nicht `Send`).
    let stream = match open(sender) {
        Ok(stream) => stream,
        Err(err) => {
            log::warn!("Musik-Pegel nicht verfügbar: {err}");
            return;
        }
    };
    log::info!("Musik-Pegel: hört mit");
    for message in receiver {
        match message {
            Message::Levels(levels) => {
                let targets = [
                    (SCENE.load(Ordering::SeqCst), crate::wallpaper::VIDEO_LABEL),
                    (dock_wants(), crate::dock_window::DOCK_LABEL),
                ];
                for (_, label) in targets.into_iter().filter(|(wanted, _)| *wanted) {
                    if let Err(err) = app.emit_to(label, LEVELS_EVENT, levels) {
                        log::warn!("Musik-Pegel senden: {err}");
                    }
                }
            }
            Message::Stop => break,
        }
    }
    drop(stream);
    log::info!("Musik-Pegel: aus");
}

fn open(sender: SyncSender<Message>) -> Result<Stream, String> {
    let device = cpal::default_host().default_output_device().ok_or("kein Ausgabegerät")?;
    let supported = device.default_output_config().map_err(|e| format!("Ausgabeformat: {e}"))?;
    let channels = usize::from(supported.channels()).max(1);
    let mut meter = Meter::new(supported.sample_rate());
    let on_error = |err| log::warn!("Musik-Pegel: {err}");
    // Ein Eingabe-Stream auf dem AUSGABEgerät = Loopback (hört mit, was abgespielt wird).
    let stream = match supported.sample_format() {
        SampleFormat::F32 => device.build_input_stream(
            supported.config(),
            move |data: &[f32], _: &_| feed(data, channels, |s| s, &mut meter, &sender),
            on_error,
            None,
        ),
        SampleFormat::I16 => device.build_input_stream(
            supported.config(),
            move |data: &[i16], _: &_| feed(data, channels, |s| f32::from(s) / 32_768.0, &mut meter, &sender),
            on_error,
            None,
        ),
        other => return Err(format!("Format {other} wird nicht unterstützt")),
    }
    .map_err(|e| format!("Loopback öffnen: {e}"))?;
    stream.play().map_err(|e| format!("Loopback starten: {e}"))?;
    Ok(stream)
}

/// Kanäle zu Mono mischen und in den Messer geben; fertige Pegel an den Thread schicken.
fn feed<T: Copy>(data: &[T], channels: usize, to_f32: impl Fn(T) -> f32, meter: &mut Meter, sender: &SyncSender<Message>) {
    for frame in data.chunks(channels) {
        let mono = frame.iter().map(|&s| to_f32(s)).sum::<f32>() / frame.len() as f32;
        if let Some(levels) = meter.push(mono) {
            // Voll? Dann diesen Wert auslassen – der nächste kommt in 33 ms.
            let _ = sender.try_send(Message::Levels(levels));
        }
    }
}
