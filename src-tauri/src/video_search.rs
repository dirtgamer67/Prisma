//! Musikvideos für Lieder aus anderen Apps (Spotify, Apple Music, …) suchen.
//!
//! Mit YT Music findet die Firefox-Erweiterung das Video. Für alle anderen Quellen fragt Prisma
//! selbst die Videosuche von YT Music (dieselbe Anfrage wie die Erweiterung, ohne Anmeldung).
//! Hier werden nur die Treffer gelesen; welcher davon das offizielle Video ist, entscheidet
//! `extension/firefox/videoMatch.js` in der Oberfläche – dieselbe getestete Regel für beide Wege.
//!
//! Netz: nur `music.youtube.com`, nur solange der Musik-Modus ein Video braucht, jede Suche gemerkt.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};
use std::time::Duration;

use serde::Serialize;
use serde_json::{json, Value};
use ureq::tls::{RootCerts, TlsConfig, TlsProvider};

const API: &str = "https://music.youtube.com/youtubei/v1/search?prettyPrint=false";
/// Suchfilter „Videos“ (wie in extension/firefox/content.js).
const VIDEO_FILTER: &str = "EgWKAQIQAWoQEAMQBBAJEAoQBRAREBAQFQ%3D%3D";
const CLIENT_VERSION: &str = "1.20250101.01.00";
const MAX_CANDIDATES: usize = 10;
const MAX_QUERY: usize = 200;
const MAX_CACHE: usize = 300;

/// Ein Suchtreffer – gleiche Felder wie die Kandidaten der Erweiterung.
#[derive(Debug, Clone, Serialize, PartialEq)]
pub struct Candidate {
    pub id: String,
    #[serde(rename = "type")]
    pub kind: Option<String>,
    pub title: String,
    /// „Kanal • Aufrufe • Länge“
    pub byline: String,
}

static CACHE: LazyLock<Mutex<HashMap<String, Vec<Candidate>>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// Videos zu „Interpret Titel“ suchen (höchstens 5 Treffer).
#[tauri::command]
pub async fn search_music_videos(query: String) -> Result<Vec<Candidate>, String> {
    let query: String = query.trim().chars().take(MAX_QUERY).collect();
    if query.is_empty() {
        return Ok(Vec::new());
    }
    if let Some(hit) = cached(&query) {
        return Ok(hit);
    }
    let found = tauri::async_runtime::spawn_blocking({
        let query = query.clone();
        move || fetch(&query)
    })
    .await
    .map_err(|e| format!("Videosuche: {e}"))?
    .inspect_err(|e| log::error!("{e}"))?;
    if let Ok(mut cache) = CACHE.lock() {
        if cache.len() >= MAX_CACHE {
            cache.clear();
        }
        cache.insert(query, found.clone());
    }
    Ok(found)
}

fn cached(query: &str) -> Option<Vec<Candidate>> {
    CACHE.lock().ok()?.get(query).cloned()
}

fn fetch(query: &str) -> Result<Vec<Candidate>, String> {
    let agent = ureq::Agent::config_builder()
        .timeout_global(Some(Duration::from_secs(8)))
        .tls_config(TlsConfig::builder().provider(TlsProvider::NativeTls).root_certs(RootCerts::PlatformVerifier).build())
        .build()
        .new_agent();
    let body = json!({
        "context": { "client": { "clientName": "WEB_REMIX", "clientVersion": CLIENT_VERSION, "hl": "de", "gl": "DE" } },
        "query": query,
        "params": VIDEO_FILTER,
    });
    let mut response = agent.post(API).send_json(&body).map_err(|e| format!("Videosuche „{query}“: {e}"))?;
    let data: Value = response.body_mut().read_json().map_err(|e| format!("Videosuche lesen: {e}"))?;
    Ok(candidates(&data))
}

/// Treffer aus der Antwort von YT Music lesen (wie `musicVideoFor` in content.js).
pub fn candidates(data: &Value) -> Vec<Candidate> {
    let mut items = Vec::new();
    find_all(data, "musicResponsiveListItemRenderer", &mut items);
    items
        .into_iter()
        .filter_map(|item| {
            let id = first_str(item, "videoId")?;
            let mut columns = Vec::new();
            find_all(item, "musicResponsiveListItemFlexColumnRenderer", &mut columns);
            let texts: Vec<String> = columns.iter().map(|c| join_runs(&c["text"])).collect();
            Some(Candidate {
                id,
                kind: first_str(item, "musicVideoType"),
                title: texts.first().cloned().unwrap_or_default(),
                byline: texts.get(1..).map(|rest| rest.join(" • ")).unwrap_or_default(),
            })
        })
        .take(MAX_CANDIDATES)
        .collect()
}

/// Alle Werte unter `key`, egal wie tief (Reihenfolge wie im Dokument).
fn find_all<'a>(value: &'a Value, key: &str, out: &mut Vec<&'a Value>) {
    match value {
        Value::Object(map) => {
            for (k, v) in map {
                if k == key {
                    out.push(v);
                }
                find_all(v, key, out);
            }
        }
        Value::Array(list) => list.iter().for_each(|v| find_all(v, key, out)),
        _ => {}
    }
}

fn first_str(value: &Value, key: &str) -> Option<String> {
    let mut found = Vec::new();
    find_all(value, key, &mut found);
    found.into_iter().find_map(|v| v.as_str().map(str::to_owned))
}

fn join_runs(text: &Value) -> String {
    text["runs"].as_array().map(|runs| runs.iter().filter_map(|r| r["text"].as_str()).collect()).unwrap_or_default()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn item(id: &str, kind: &str, title: &str, byline: &str) -> Value {
        json!({ "musicResponsiveListItemRenderer": {
            "flexColumns": [
                { "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [{ "text": title }] } } },
                { "musicResponsiveListItemFlexColumnRenderer": { "text": { "runs": [{ "text": byline }] } } }
            ],
            "overlay": { "watchEndpoint": { "videoId": id,
                "watchEndpointMusicSupportedConfigs": { "watchEndpointMusicConfig": { "musicVideoType": kind } } } }
        }})
    }

    #[test]
    fn reads_candidates_in_order() {
        let data = json!({ "contents": { "sections": [
            item("dQw4w9WgXcQ", "MUSIC_VIDEO_TYPE_OMV", "Never Gonna Give You Up", "Rick Astley • 1,8 Mrd. Aufrufe • 3:34"),
            item("abc", "MUSIC_VIDEO_TYPE_UGC", "Cover", "Fan • 10 Aufrufe • 3:30"),
        ]}});
        let found = candidates(&data);
        assert_eq!(found.len(), 2);
        assert_eq!(found[0].id, "dQw4w9WgXcQ");
        assert_eq!(found[0].kind.as_deref(), Some("MUSIC_VIDEO_TYPE_OMV"));
        assert_eq!(found[0].title, "Never Gonna Give You Up");
        assert_eq!(found[0].byline, "Rick Astley • 1,8 Mrd. Aufrufe • 3:34");
    }

    #[test]
    fn skips_items_without_video_and_limits_count() {
        let mut sections = vec![json!({ "musicResponsiveListItemRenderer": { "flexColumns": [] } })];
        sections.extend((0..MAX_CANDIDATES + 3).map(|i| item(&format!("v{i}"), "MUSIC_VIDEO_TYPE_OMV", "T", "A • 1 • 3:00")));
        let found = candidates(&json!({ "s": sections }));
        assert_eq!(found.len(), MAX_CANDIDATES);
        assert_eq!(found[0].id, "v0");
    }

    #[test]
    #[ignore = "braucht Internet"]
    fn finds_real_video() {
        let found = fetch("Rick Astley Never Gonna Give You Up").expect("Suche");
        assert!(found.iter().any(|c| c.id == "dQw4w9WgXcQ"), "{found:?}");
    }
}
