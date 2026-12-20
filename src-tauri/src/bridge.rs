//! Lokaler WebSocket-Server für die Prisma-Firefox-Erweiterung (extension/firefox).
//!
//! - lauscht nur auf 127.0.0.1 → aus dem Netzwerk nicht erreichbar
//! - nimmt nur Verbindungen unserer Browser-Erweiterung an (Origin `moz-extension://` bzw. feste `chrome-extension://`-ID),
//!   damit keine Webseite sich mit dem Dock verbinden kann
//! - Erweiterung → Dock: genaue Position aus YT Music; Dock → Erweiterung: Play/Pause/Weiter
//!
//! Pro Verbindung wartet ein Thread blockierend auf Nachrichten (kein Polling).

use std::net::{TcpListener, TcpStream};
use std::sync::atomic::{AtomicU64, AtomicUsize, Ordering};
use std::sync::{Arc, Condvar, Mutex};
use std::time::{Duration, Instant};

use serde::Deserialize;
use tungstenite::handshake::server::{ErrorResponse, Request, Response};
use tungstenite::http::StatusCode;
use tungstenite::protocol::{Role, WebSocketConfig};
use tungstenite::{Message, WebSocket};

use crate::lyrics::YoutubeLyrics;
use crate::media_merge::ExtensionTrack;

/// Fester Port, den auch die Erweiterung kennt (extension/firefox/background.js).
pub const PORT: u16 = 47813;
/// Ohne neue Meldung so lange gilt die Erweiterung als weg (sie meldet sich auch pausiert jede Sekunde).
pub const STALE_AFTER: Duration = Duration::from_secs(3);
const MAX_MESSAGE_BYTES: usize = 64 * 1024;
const MAX_CLIENTS: usize = 4;

type Notify = Arc<dyn Fn() + Send + Sync>;

struct Latest {
    track: ExtensionTrack,
    received: Instant,
}

static LATEST: Mutex<Option<Latest>> = Mutex::new(None);
/// Schreib-Seite jeder Verbindung (für Befehle ans YT-Music-Tab).
static WRITERS: Mutex<Vec<(u64, WebSocket<TcpStream>)>> = Mutex::new(Vec::new());
/// Songtexte, die die Erweiterung von YT Music geholt hat: Video-ID → Text (None = YT hat keinen).
static YT_LYRICS: Mutex<Vec<(String, Option<YoutubeLyrics>)>> = Mutex::new(Vec::new());
static YT_LYRICS_ARRIVED: Condvar = Condvar::new();
const YT_LYRICS_KEEP: usize = 20;
static CLIENTS: AtomicUsize = AtomicUsize::new(0);
static NEXT_ID: AtomicU64 = AtomicU64::new(1);

#[derive(Deserialize)]
#[serde(tag = "type", rename_all = "lowercase")]
enum Incoming {
    /// Aktueller Stand des Players.
    State(ExtensionTrack),
    /// Tab zu oder nichts mehr geladen.
    Gone,
    /// Songtext, den die Erweiterung bei YT Music nachgeschlagen hat.
    Lyrics {
        #[serde(rename = "videoId")]
        video_id: String,
        text: Option<String>,
        /// LRC-Text mit den Zeitstempeln von YT Music (fehlt bei älteren Erweiterungen).
        #[serde(default)]
        synced: Option<String>,
        /// Lieferant der Zeitstempel, z. B. "Musixmatch".
        #[serde(default)]
        source: Option<String>,
    },
    /// Warteschlange ab dem laufenden Lied (nur bei Änderungen).
    Queue { items: Vec<crate::queue::QueueItem> },
}

/// Server starten. `notify` wird nach jeder Änderung aufgerufen.
pub fn start(notify: impl Fn() + Send + Sync + 'static) {
    let notify: Notify = Arc::new(notify);
    let spawned = std::thread::Builder::new().name("extension-bridge".into()).spawn(move || {
        let listener = match TcpListener::bind(("127.0.0.1", PORT)) {
            Ok(listener) => listener,
            Err(err) => {
                log::warn!("Erweiterungs-Server auf Port {PORT} nicht gestartet: {err}");
                return;
            }
        };
        log::info!("Erweiterungs-Server wartet auf 127.0.0.1:{PORT}");
        for stream in listener.incoming() {
            match stream {
                Ok(stream) => accept(stream, notify.clone()),
                Err(err) => log::warn!("Verbindung der Erweiterung: {err}"),
            }
        }
    });
    if let Err(err) = spawned {
        log::error!("Erweiterungs-Server starten: {err}");
    }
}

/// Stand der Erweiterung, solange er frisch ist.
pub fn active_track() -> Option<ExtensionTrack> {
    let latest = LATEST.lock().ok()?;
    latest.as_ref().filter(|l| l.received.elapsed() < STALE_AFTER).map(|l| l.track.clone())
}

/// Wie lange der aktuelle Stand noch frisch ist. None = keiner da oder schon
/// abgelaufen – dann braucht der Medien-Thread keinen Wecker (kein Polling).
pub fn time_until_stale() -> Option<Duration> {
    let latest = LATEST.lock().ok()?;
    let age = latest.as_ref()?.received.elapsed();
    STALE_AFTER.checked_sub(age).filter(|left| !left.is_zero())
}

/// Songtext von YT Music für ein Video. Wartet höchstens `timeout`, falls die
/// Erweiterung ihn gerade noch holt (ohne Erweiterung: sofort `None`).
pub fn youtube_lyrics(video_id: &str, timeout: Duration) -> Option<YoutubeLyrics> {
    let list = YT_LYRICS.lock().ok()?;
    let known = |list: &Vec<(String, Option<YoutubeLyrics>)>| list.iter().any(|(id, _)| id == video_id);
    let list = if known(&list) || CLIENTS.load(Ordering::SeqCst) == 0 {
        list
    } else {
        // Condvar: schläft, bis ein neuer Songtext ankommt – kein Polling.
        YT_LYRICS_ARRIVED.wait_timeout_while(list, timeout, |list| !known(list)).ok()?.0
    };
    list.iter().find(|(id, _)| id == video_id).and_then(|(_, text)| text.clone())
}

fn store_youtube_lyrics(video_id: String, lyrics: Option<YoutubeLyrics>) {
    let Ok(mut list) = YT_LYRICS.lock() else {
        log::error!("Songtext-Liste gesperrt");
        return;
    };
    list.retain(|(id, _)| *id != video_id);
    list.push((video_id, lyrics));
    if list.len() > YT_LYRICS_KEEP {
        list.remove(0);
    }
    YT_LYRICS_ARRIVED.notify_all();
}

/// Befehl an das YT-Music-Tab schicken ("toggle", "next", "previous", "shuffle", "repeat").
pub fn send_command(action: &str) -> Result<(), String> {
    send(&serde_json::json!({ "type": "control", "action": action }))
}

/// YT Music an diese Stelle spulen (ms ab Liedanfang).
pub fn send_seek(position_ms: u64) -> Result<(), String> {
    send(&serde_json::json!({ "type": "control", "action": "seek", "positionMs": position_ms }))
}

fn send(message: &serde_json::Value) -> Result<(), String> {
    let text = message.to_string();
    let mut writers = WRITERS.lock().map_err(|_| "Erweiterungs-Verbindungen gesperrt".to_string())?;
    let mut sent = false;
    for (_, writer) in writers.iter_mut() {
        match writer.send(Message::text(text.clone())) {
            Ok(()) => sent = true,
            Err(err) => log::warn!("Befehl an die Erweiterung: {err}"),
        }
    }
    if sent { Ok(()) } else { Err("Browser-Erweiterung ist nicht verbunden".into()) }
}

/// ID der Chromium-Fassung (Chrome, Edge, Opera, Brave) – fest durch den Schlüssel in
/// extension/chromium/manifest.json. Andere Chromium-Erweiterungen dürfen nicht.
const CHROMIUM_EXTENSION: &str = "chrome-extension://fnajhplkkhhihpkhhopcdofjiicnfjph";

/// Nur unsere Browser-Erweiterung darf sich verbinden (Firefox vergibt pro Installation eine
/// zufällige ID, deshalb dort jede `moz-extension://`; Webseiten können den Origin nicht fälschen).
pub fn is_allowed_origin(origin: &str) -> bool {
    origin.starts_with("moz-extension://") || origin == CHROMIUM_EXTENSION
}

fn accept(stream: TcpStream, notify: Notify) {
    if CLIENTS.fetch_add(1, Ordering::SeqCst) >= MAX_CLIENTS {
        CLIENTS.fetch_sub(1, Ordering::SeqCst);
        log::warn!("Zu viele Verbindungen zur Erweiterung – abgelehnt");
        return;
    }
    let spawned = std::thread::Builder::new().name("extension-client".into()).spawn(move || {
        let id = NEXT_ID.fetch_add(1, Ordering::SeqCst);
        if let Err(err) = serve(stream, id, &notify) {
            log::warn!("Erweiterung: {err}");
        }
        if let Ok(mut writers) = WRITERS.lock() {
            writers.retain(|(other, _)| *other != id);
        }
        CLIENTS.fetch_sub(1, Ordering::SeqCst);
    });
    if let Err(err) = spawned {
        CLIENTS.fetch_sub(1, Ordering::SeqCst);
        log::error!("Thread für die Erweiterung: {err}");
    }
}

fn serve(stream: TcpStream, id: u64, notify: &Notify) -> Result<(), String> {
    let config = WebSocketConfig::default()
        .max_message_size(Some(MAX_MESSAGE_BYTES))
        .max_frame_size(Some(MAX_MESSAGE_BYTES));
    // Zweiter Griff auf dieselbe Verbindung zum Schreiben: so kann ein anderer
    // Thread Befehle senden, während dieser hier blockierend liest.
    let write_half = stream.try_clone().map_err(|e| format!("Verbindung teilen: {e}"))?;
    let mut socket = tungstenite::accept_hdr_with_config(stream, check_origin, Some(config))
        .map_err(|e| format!("Handshake: {e}"))?;
    let writer = WebSocket::from_raw_socket(write_half, Role::Server, Some(config));
    WRITERS.lock().map_err(|_| "Verbindungsliste gesperrt".to_string())?.push((id, writer));
    log::info!("Firefox-Erweiterung verbunden");

    let result = loop {
        match socket.read() {
            Ok(Message::Text(text)) => handle_text(&text, notify),
            // Nach "Close" weiterlesen: read() schickt dabei die Bestätigung und meldet dann ConnectionClosed.
            Ok(Message::Close(_)) => {}
            Ok(_) => {} // Ping, Pong, Binärdaten: nichts zu tun
            Err(tungstenite::Error::ConnectionClosed | tungstenite::Error::AlreadyClosed) => break Ok(()),
            Err(err) => break Err(format!("Lesen: {err}")),
        }
    };
    log::info!("Firefox-Erweiterung getrennt");
    if let Ok(mut latest) = LATEST.lock() {
        *latest = None;
    }
    notify();
    result
}

fn check_origin(request: &Request, response: Response) -> Result<Response, ErrorResponse> {
    let origin = request.headers().get("origin").and_then(|o| o.to_str().ok()).unwrap_or("");
    if is_allowed_origin(origin) {
        return Ok(response);
    }
    log::warn!("Verbindung von fremder Herkunft abgelehnt: {origin:?}");
    let mut refused = ErrorResponse::new(Some("Nur die Prisma-Erweiterung darf sich verbinden".into()));
    *refused.status_mut() = StatusCode::FORBIDDEN;
    Err(refused)
}

fn handle_text(text: &str, notify: &Notify) {
    let incoming = match serde_json::from_str::<Incoming>(text) {
        Ok(incoming) => incoming,
        Err(err) => {
            log::warn!("Unlesbare Nachricht der Erweiterung: {err}");
            return;
        }
    };
    let next = match incoming {
        Incoming::State(track) => Some(Latest { track, received: Instant::now() }),
        Incoming::Gone => {
            crate::queue::update(Vec::new());
            None
        }
        Incoming::Lyrics { video_id, text, synced, source } => {
            return store_youtube_lyrics(video_id, YoutubeLyrics::new(text, synced, source));
        }
        Incoming::Queue { items } => return crate::queue::update(items),
    };
    let Ok(mut latest) = LATEST.lock() else {
        log::error!("Erweiterungs-Stand gesperrt");
        return;
    };
    *latest = next;
    drop(latest);
    notify();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn only_our_browser_extension_may_connect() {
        assert!(is_allowed_origin("moz-extension://1234-abcd"));
        assert!(is_allowed_origin("chrome-extension://fnajhplkkhhihpkhhopcdofjiicnfjph"));
        assert!(!is_allowed_origin("chrome-extension://aaaaaaaaaaaaaaaaaaaaaaaaaaaaaaaa"));
        assert!(!is_allowed_origin("chrome-extension://fnajhplkkhhihpkhhopcdofjiicnfjphx"));
        assert!(!is_allowed_origin("https://evil.example"));
        assert!(!is_allowed_origin("https://music.youtube.com"));
        assert!(!is_allowed_origin(""));
    }

    #[test]
    fn reads_state_and_gone_messages() {
        let state = r#"{"type":"state","title":"Lied","artist":"Band","positionMs":1000.5,
            "durationMs":null,"paused":false,"sentAtMs":1700000000000,"videoId":"abc"}"#;
        match serde_json::from_str::<Incoming>(state).unwrap() {
            Incoming::State(track) => {
                assert_eq!(track.title, "Lied");
                assert_eq!(track.duration_ms, None);
                assert_eq!(track.video_id.as_deref(), Some("abc"));
            }
            _ => panic!("falscher Typ"),
        }
        assert!(matches!(serde_json::from_str::<Incoming>(r#"{"type":"gone"}"#).unwrap(), Incoming::Gone));
        assert!(serde_json::from_str::<Incoming>(r#"{"type":"hack"}"#).is_err());
        let lyrics = r#"{"type":"lyrics","videoId":"abc","text":null}"#;
        assert!(matches!(serde_json::from_str::<Incoming>(lyrics).unwrap(), Incoming::Lyrics { text: None, .. }));
    }
}
