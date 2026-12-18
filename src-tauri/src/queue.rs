//! Warteschlange von YT Music für den Musik-Modus („Now playing“-Liste).
//! Die Firefox-Erweiterung schickt sie nur bei Änderungen; hier wird sie geprüft,
//! gemerkt und als Ereignis `queue-changed` an die Oberfläche gemeldet.

use std::sync::{Mutex, OnceLock};

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter};

pub const QUEUE_EVENT: &str = "queue-changed";
/// Mehr passt im Musik-Modus ohnehin nicht auf den Bildschirm.
const MAX_ITEMS: usize = 10;
const MAX_TEXT_CHARS: usize = 300;

/// Ein Lied in der Warteschlange.
#[derive(Debug, Clone, Default, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct QueueItem {
    pub video_id: String,
    pub title: String,
    pub artist: String,
    /// Kleines Cover (https, nur von YouTube/Google).
    #[serde(default)]
    pub thumbnail: Option<String>,
    /// Das Lied, das gerade läuft.
    #[serde(default)]
    pub current: bool,
}

static QUEUE: Mutex<Vec<QueueItem>> = Mutex::new(Vec::new());
static APP: OnceLock<AppHandle> = OnceLock::new();

/// Beim Start einmal aufrufen – danach können Änderungen gemeldet werden.
pub fn init(app: AppHandle) {
    if APP.set(app).is_err() {
        log::warn!("Warteschlange wurde schon eingerichtet");
    }
}

/// Aktuelle Warteschlange (leer, wenn keine Erweiterung verbunden ist).
pub fn current() -> Vec<QueueItem> {
    QUEUE.lock().map(|queue| queue.clone()).unwrap_or_default()
}

/// Neue Warteschlange übernehmen; nur echte Änderungen werden gemeldet.
pub fn update(items: Vec<QueueItem>) {
    let items = sanitize(items);
    let Ok(mut queue) = QUEUE.lock() else {
        log::error!("Warteschlange gesperrt");
        return;
    };
    if *queue == items {
        return;
    }
    queue.clone_from(&items);
    drop(queue);
    if let Some(app) = APP.get()
        && let Err(err) = app.emit(QUEUE_EVENT, &items)
    {
        log::warn!("Warteschlange melden: {err}");
    }
}

/// Nur gültige Einträge, Texte gekürzt, Bilder nur von YouTube/Google über https.
pub fn sanitize(items: Vec<QueueItem>) -> Vec<QueueItem> {
    let cut = |text: &str| text.chars().take(MAX_TEXT_CHARS).collect::<String>();
    items
        .into_iter()
        .filter(|item| !item.video_id.is_empty())
        .take(MAX_ITEMS)
        .map(|item| QueueItem {
            title: cut(&item.title),
            artist: cut(&item.artist),
            thumbnail: item.thumbnail.filter(|url| is_allowed_image(url)),
            ..item
        })
        .collect()
}

/// Darf die Oberfläche dieses Bild laden? Nur Cover-Server von YouTube/Google.
pub fn is_allowed_image(url: &str) -> bool {
    let Some(rest) = url.strip_prefix("https://") else {
        return false;
    };
    let host = rest.split(['/', '?', '#']).next().unwrap_or_default();
    host == "i.ytimg.com" || host.ends_with(".googleusercontent.com") || host.ends_with(".ggpht.com")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, thumbnail: &str) -> QueueItem {
        QueueItem { video_id: id.into(), title: "Lied".into(), thumbnail: Some(thumbnail.into()), ..Default::default() }
    }

    #[test]
    fn only_youtube_images_over_https() {
        assert!(is_allowed_image("https://yt3.googleusercontent.com/abc=w120-h120"));
        assert!(is_allowed_image("https://lh3.googleusercontent.com/abc"));
        assert!(is_allowed_image("https://i.ytimg.com/vi/x/hq.jpg"));
        assert!(!is_allowed_image("http://i.ytimg.com/vi/x/hq.jpg"));
        assert!(!is_allowed_image("https://googleusercontent.com.evil.example/x"));
        assert!(!is_allowed_image("file:///C:/secret.png"));
    }

    #[test]
    fn sanitize_drops_bad_entries_and_limits_length() {
        let mut items = vec![item("", "https://i.ytimg.com/a"), item("a", "https://evil.example/x.png")];
        items.extend((0..20).map(|i| item(&format!("id{i}"), "https://i.ytimg.com/a")));
        items[1].title = "x".repeat(1000);
        let clean = sanitize(items);
        assert_eq!(clean.len(), MAX_ITEMS);
        assert_eq!(clean[0].video_id, "a");
        assert_eq!(clean[0].thumbnail, None);
        assert_eq!(clean[0].title.chars().count(), MAX_TEXT_CHARS);
        assert_eq!(clean[1].thumbnail.as_deref(), Some("https://i.ytimg.com/a"));
    }

    #[test]
    fn reads_the_message_of_the_extension() {
        let json = r#"{"videoId":"abc","title":"T","artist":"A","thumbnail":null,"current":true}"#;
        let parsed: QueueItem = serde_json::from_str(json).unwrap();
        assert!(parsed.current);
        assert_eq!(parsed.thumbnail, None);
    }
}
