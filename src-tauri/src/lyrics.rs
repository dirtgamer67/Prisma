//! Songtexte von lrclib.net (freie Datenbank mit zeitgestempelten Zeilen).
//!
//! Wird nur geladen, wenn die Oberfläche danach fragt (neuer Titel) und die
//! Einstellung `lyrics` an ist. Ergebnisse bleiben im Speicher, damit derselbe
//! Titel nicht zweimal angefragt wird. Gesendet werden nur Titel, Interpret,
//! Album und Dauer – sonst nichts.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use serde::{Deserialize, Serialize};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

const API: &str = "https://lrclib.net/api";
const USER_AGENT: &str = concat!("Prisma-Dock/", env!("CARGO_PKG_VERSION"), " (lokales Desktop-Dock)");
/// Treffer der Suche, deren Länge so weit abweicht, sind wohl eine andere Version.
const MAX_DURATION_DIFF_S: f64 = 5.0;

/// Songtext für die Oberfläche.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Lyrics {
    /// LRC-Text mit Zeitstempeln, z. B. "[00:18.83]Erste Zeile".
    pub synced: Option<String>,
    /// Text ohne Zeiten (falls es keinen synchronisierten gibt).
    pub plain: Option<String>,
    pub instrumental: bool,
    /// Woher der Text stammt (wird im Songtext-Fenster genannt).
    pub source: String,
}

/// Songtext, den die Firefox-Erweiterung bei YT Music gefunden hat.
#[derive(Debug, Clone, Default, PartialEq)]
pub struct YoutubeLyrics {
    /// LRC-Text – Zeitstempel von YT Music, passen genau zur gespielten Audiospur.
    pub synced: Option<String>,
    pub plain: Option<String>,
    /// Lieferant, z. B. "Musixmatch".
    pub source: Option<String>,
}

impl YoutubeLyrics {
    /// `None`, wenn weder Text noch Zeitstempel da sind.
    pub fn new(plain: Option<String>, synced: Option<String>, source: Option<String>) -> Option<Self> {
        let non_empty = |text: Option<String>| text.filter(|t| !t.trim().is_empty());
        let lyrics = Self { synced: non_empty(synced), plain: non_empty(plain), source: non_empty(source) };
        (lyrics.synced.is_some() || lyrics.plain.is_some()).then_some(lyrics)
    }

    fn into_lyrics(self) -> Lyrics {
        let source = match &self.source {
            Some(name) => format!("YouTube Music · {name}"),
            None => "YouTube Music".into(),
        };
        Lyrics { synced: self.synced, plain: self.plain, instrumental: false, source }
    }
}

/// Ein Eintrag, wie lrclib ihn liefert.
#[derive(Debug, Clone, Default, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct Record {
    pub synced_lyrics: Option<String>,
    pub plain_lyrics: Option<String>,
    #[serde(default)]
    pub instrumental: bool,
    /// Länge in Sekunden.
    pub duration: Option<f64>,
}

static CACHE: LazyLock<Mutex<HashMap<String, Option<Lyrics>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// Songtext suchen. `Ok(None)` = lrclib kennt den Titel nicht.
pub fn fetch(artist: &str, title: &str, album: &str, duration_ms: Option<u64>) -> Result<Option<Lyrics>, String> {
    let key = format!("{artist}\u{1f}{title}\u{1f}{album}").to_lowercase();
    if let Some(hit) = CACHE.lock().ok().and_then(|cache| cache.get(&key).cloned()) {
        return Ok(hit);
    }
    let result = fetch_uncached(artist, title, album, duration_ms)?;
    if let Ok(mut cache) = CACHE.lock() {
        cache.insert(key, result.clone());
    }
    Ok(result)
}

fn fetch_uncached(artist: &str, title: &str, album: &str, duration_ms: Option<u64>) -> Result<Option<Lyrics>, String> {
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(8)))
        .user_agent(USER_AGENT)
        .tls_config(TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build())
        .build()
        .new_agent();

    // 1. Genaue Abfrage (lrclib sucht selbst die passende Version).
    let mut request = agent.get(format!("{API}/get")).query("artist_name", artist).query("track_name", title);
    if !album.is_empty() {
        request = request.query("album_name", album);
    }
    if let Some(ms) = duration_ms {
        request = request.query("duration", (ms / 1000).to_string());
    }
    let exact = match request.call() {
        Ok(mut response) => {
            let record: Record = response.body_mut().read_json().map_err(|e| format!("Songtext lesen: {e}"))?;
            to_lyrics(record)
        }
        Err(ureq::Error::StatusCode(404)) => None, // nicht gefunden → Suche probieren
        Err(err) => return Err(format!("Songtext laden: {err}")),
    };
    if exact.as_ref().is_some_and(|lyrics| lyrics.synced.is_some() || lyrics.instrumental) {
        return Ok(exact);
    }

    // 2. Suche mit bereinigtem Titel ("(Official Video)" & Co. stören die Suche).
    //    Auch wenn es schon einen Text ohne Zeiten gibt: vielleicht findet sie einen mit.
    let records: Vec<Record> = agent
        .get(format!("{API}/search"))
        .query("artist_name", artist)
        .query("track_name", clean_title(title))
        .call()
        .map_err(|e| format!("Songtext suchen: {e}"))?
        .body_mut()
        .read_json()
        .map_err(|e| format!("Suchergebnis lesen: {e}"))?;
    let found = best_match(records, duration_ms).and_then(to_lyrics);
    Ok(prefer_synced(exact, found))
}

/// Von zwei Kandidaten den mit Zeitstempeln nehmen, sonst den ersten vorhandenen.
fn prefer_synced(first: Option<Lyrics>, second: Option<Lyrics>) -> Option<Lyrics> {
    match (&first, &second) {
        (Some(a), Some(b)) if a.synced.is_none() && b.synced.is_some() => second,
        _ => first.or(second),
    }
}

/// Besten Suchtreffer wählen: synchronisierter Text zuerst, dann die passendste Länge.
pub fn best_match(records: Vec<Record>, duration_ms: Option<u64>) -> Option<Record> {
    let target = duration_ms.map(|ms| ms as f64 / 1000.0);
    let diff = |r: &Record| match (target, r.duration) {
        (Some(t), Some(d)) => (t - d).abs(),
        _ => 0.0,
    };
    records
        .into_iter()
        .filter(|r| r.synced_lyrics.is_some() || r.plain_lyrics.is_some() || r.instrumental)
        .filter(|r| diff(r) <= MAX_DURATION_DIFF_S)
        .min_by(|a, b| {
            let rank = |r: &Record| u8::from(r.synced_lyrics.is_none());
            rank(a).cmp(&rank(b)).then(diff(a).total_cmp(&diff(b)))
        })
}

fn to_lyrics(record: Record) -> Option<Lyrics> {
    let non_empty = |text: Option<String>| text.filter(|t| !t.trim().is_empty());
    let lyrics = Lyrics {
        synced: non_empty(record.synced_lyrics),
        plain: non_empty(record.plain_lyrics),
        instrumental: record.instrumental,
        source: "lrclib.net".into(),
    };
    (lyrics.synced.is_some() || lyrics.plain.is_some() || lyrics.instrumental).then_some(lyrics)
}

/// Welcher Songtext gewinnt? Der Reihe nach:
/// 1. Zeitstempel von YT Music – gehören genau zur gespielten Audiospur;
/// 2. Zeitstempel von lrclib – von Fans getippt, passen oft, aber nicht immer;
/// 3. irgendein Text ohne Zeiten (lieber als keiner).
pub fn pick(lrclib: Option<Lyrics>, youtube: Option<YoutubeLyrics>) -> Option<Lyrics> {
    if youtube.as_ref().is_some_and(|yt| yt.synced.is_some()) {
        return youtube.map(YoutubeLyrics::into_lyrics);
    }
    match lrclib {
        Some(found) if found.synced.is_some() || found.plain.is_some() => Some(found),
        other => youtube.map(YoutubeLyrics::into_lyrics).or(other),
    }
}

/// Zusätze wie "(Official Video)" oder "[Lyrics]" aus Video-Titeln entfernen.
pub fn clean_title(title: &str) -> String {
    const NOISE: [&str; 9] = ["official", "video", "lyric", "audio", "visualizer", "remaster", " mv", "hd", "4k"];
    let mut result = String::new();
    let mut rest = title;
    while let Some(start) = rest.find(['(', '[']) {
        let close = if rest[start..].starts_with('(') { ')' } else { ']' };
        let Some(len) = rest[start..].find(close) else { break };
        let inner = rest[start + 1..start + len].to_lowercase();
        result.push_str(&rest[..start]);
        if !NOISE.iter().any(|word| format!(" {inner}").contains(word)) {
            result.push_str(&rest[start..=start + len]); // z. B. "(feat. X)" behalten
        }
        rest = &rest[start + len + 1..];
    }
    result.push_str(rest);
    result.split_whitespace().collect::<Vec<_>>().join(" ")
}

#[cfg(test)]
mod tests {
    use super::*;

    fn record(synced: bool, duration: f64) -> Record {
        Record {
            synced_lyrics: synced.then(|| "[00:01.00]a".to_string()),
            plain_lyrics: Some("a".into()),
            instrumental: false,
            duration: Some(duration),
        }
    }

    #[test]
    fn prefers_synced_lyrics_then_closest_duration() {
        let records = vec![record(false, 200.0), record(true, 203.0), record(true, 200.5)];
        let best = best_match(records, Some(200_000)).unwrap();
        assert_eq!(best.duration, Some(200.5));
    }

    #[test]
    fn skips_versions_with_very_different_length() {
        let records = vec![record(true, 260.0)];
        assert!(best_match(records, Some(200_000)).is_none());
    }

    #[test]
    fn synced_lyrics_win_over_plain_ones() {
        let plain = Lyrics { plain: Some("a".into()), ..Default::default() };
        let synced = Lyrics { synced: Some("[00:01.00]a".into()), ..Default::default() };
        assert_eq!(prefer_synced(Some(plain.clone()), Some(synced.clone())), Some(synced.clone()));
        assert_eq!(prefer_synced(Some(plain.clone()), None), Some(plain));
        assert_eq!(prefer_synced(None, Some(synced.clone())), Some(synced));
    }

    #[test]
    fn youtube_plain_text_fills_gaps_but_never_beats_timestamps() {
        let synced = Lyrics { synced: Some("[00:01.00]a".into()), ..Default::default() };
        let yt = YoutubeLyrics::new(Some("Zeile".into()), None, None);
        assert_eq!(pick(Some(synced.clone()), yt.clone()), Some(synced));
        assert_eq!(pick(None, yt.clone()).unwrap().source, "YouTube Music");
        let instrumental = Lyrics { instrumental: true, ..Default::default() };
        assert_eq!(pick(Some(instrumental), yt).unwrap().plain.as_deref(), Some("Zeile"));
        assert_eq!(YoutubeLyrics::new(Some("  ".into()), None, None), None);
    }

    #[test]
    fn youtube_timestamps_win_over_lrclib() {
        let lrclib = Lyrics { synced: Some("[00:01.00]a".into()), source: "lrclib.net".into(), ..Default::default() };
        let yt = YoutubeLyrics::new(Some("a".into()), Some("[00:01.25]a".into()), Some("Musixmatch".into()));
        let best = pick(Some(lrclib), yt).unwrap();
        assert_eq!(best.synced.as_deref(), Some("[00:01.25]a"));
        assert_eq!(best.source, "YouTube Music · Musixmatch");
    }

    #[test]
    fn empty_texts_count_as_missing() {
        let empty = Record { synced_lyrics: Some("  ".into()), plain_lyrics: None, instrumental: false, duration: None };
        assert!(to_lyrics(empty).is_none());
    }

    /// Echte Anfrage an lrclib.net – nur von Hand: `cargo test -- --ignored`.
    #[test]
    #[ignore]
    fn fetches_real_lyrics() {
        let lyrics = fetch("Rick Astley", "Never Gonna Give You Up (Official Video)", "", Some(213_000)).unwrap().unwrap();
        assert!(lyrics.synced.unwrap().contains("[00:"));
    }

    #[test]
    fn clean_title_removes_video_noise_but_keeps_features() {
        assert_eq!(clean_title("Song (Official Video)"), "Song");
        assert_eq!(clean_title("Song [Lyrics] (feat. Someone)"), "Song (feat. Someone)");
        assert_eq!(clean_title("Plain Title"), "Plain Title");
        assert_eq!(clean_title("Broken (bracket"), "Broken (bracket");
    }
}
