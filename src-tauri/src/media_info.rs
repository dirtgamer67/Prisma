//! Liest, was gerade spielt, aus der Windows-Medienschnittstelle (SMTC).
//! Jede App, die Musik abspielt (Firefox mit YT Music, Spotify …), meldet dort
//! Titel, Interpret, Cover, Status und Position.

use base64::Engine;
use serde::Serialize;
use windows::Media::Control::{
    GlobalSystemMediaTransportControlsSession as Session,
    GlobalSystemMediaTransportControlsSessionPlaybackStatus as PlaybackStatus,
};
use windows::Storage::Streams::DataReader;

/// Größte Cover-Datei, die wir übernehmen (danach wäre das Ereignis unnötig groß).
const MAX_COVER_BYTES: u64 = 2 * 1024 * 1024;

/// Was gerade spielt – so geht es an die Oberfläche.
#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MediaInfo {
    /// App-Kennung der Quelle (z. B. "308046B0AF4A39CB" für Firefox).
    pub source: String,
    pub title: String,
    pub artist: String,
    pub album: String,
    pub playing: bool,
    /// Position in ms zum Zeitpunkt `position_at_ms`, falls die App sie meldet.
    pub position_ms: Option<u64>,
    /// Unix-Zeit (ms), zu der `position_ms` galt.
    pub position_at_ms: Option<u64>,
    pub duration_ms: Option<u64>,
    pub can_next: bool,
    pub can_previous: bool,
    /// Cover als data-URL (wird gesondert geladen, siehe `read_cover`).
    pub cover: Option<String>,
    /// YouTube-Video-ID (nur von der Firefox-Erweiterung; für das Musikvideo in Etappe 4).
    pub video_id: Option<String>,
    /// Musikvideo zum Lied (YouTube-ID), falls die Erweiterung eins gefunden hat.
    pub music_video_id: Option<String>,
    /// Musikvideo des nächsten Lieds in der Warteschlange (zum Vorladen).
    pub next_music_video_id: Option<String>,
    /// Zufallsmix an? None = unbekannt (nur die Erweiterung kann das melden und schalten).
    pub shuffle: Option<bool>,
    /// Wiederholen: "NONE", "ALL" oder "ONE"; None = unbekannt.
    pub repeat: Option<String>,
}

/// Titel, Status und Zeitleiste lesen (ohne Cover – das ist teurer und ändert sich selten).
pub fn read(session: &Session) -> windows::core::Result<MediaInfo> {
    let props = session.TryGetMediaPropertiesAsync()?.join()?;
    let playback = session.GetPlaybackInfo()?;
    let controls = playback.Controls()?;
    let timeline = session.GetTimelineProperties()?;

    let end = timeline.EndTime()?.duration;
    let updated = timeline.LastUpdatedTime()?.universal_time;
    let has_timeline = end > 0 && updated > 0;

    Ok(MediaInfo {
        source: session.SourceAppUserModelId()?.to_string_lossy(),
        title: props.Title()?.to_string_lossy(),
        artist: props.Artist()?.to_string_lossy(),
        album: props.AlbumTitle()?.to_string_lossy(),
        playing: playback.PlaybackStatus()? == PlaybackStatus::Playing,
        position_ms: has_timeline.then(|| ticks_to_ms(timeline.Position().map(|p| p.duration).unwrap_or(0))),
        position_at_ms: has_timeline.then(|| filetime_to_unix_ms(updated)),
        duration_ms: has_timeline.then(|| ticks_to_ms(end)),
        can_next: controls.IsNextEnabled()?,
        can_previous: controls.IsPreviousEnabled()?,
        cover: None,
        video_id: None,
        music_video_id: None,
        next_music_video_id: None,
        shuffle: None,
        repeat: None,
    })
}

/// Cover als data-URL lesen. `Ok(None)`, wenn die App keins liefert.
pub fn read_cover(session: &Session) -> Result<Option<String>, String> {
    let props = match session.TryGetMediaPropertiesAsync().and_then(|op| op.join()) {
        Ok(props) => props,
        Err(err) if is_not_ready(&err) => return Ok(None),
        Err(err) => return Err(format!("Medien-Eigenschaften: {err}")),
    };
    let Ok(reference) = props.Thumbnail() else {
        return Ok(None); // keine Vorschau gesetzt
    };
    let stream = reference
        .OpenReadAsync()
        .and_then(|op| op.join())
        .map_err(|e| format!("Cover öffnen: {e}"))?;
    let size = stream.Size().map_err(|e| format!("Cover-Größe: {e}"))?;
    if size == 0 || size > MAX_COVER_BYTES {
        return Ok(None);
    }
    let mime = stream.ContentType().map(|m| m.to_string_lossy()).unwrap_or_default();
    let reader = DataReader::CreateDataReader(&stream).map_err(|e| format!("Cover-Leser: {e}"))?;
    let loaded = reader
        .LoadAsync(size as u32)
        .and_then(|op| op.join())
        .map_err(|e| format!("Cover laden: {e}"))?;
    let mut bytes = vec![0u8; loaded as usize];
    reader.ReadBytes(&mut bytes).map_err(|e| format!("Cover lesen: {e}"))?;
    Ok(Some(data_url(&mime, &bytes)))
}

/// Windows meldet eine neue Sitzung oft, bevor die App ihre Daten fertig hat
/// (ERROR_NOT_READY). Das ist kein Fehler – das nächste Ereignis bringt die Daten.
pub fn is_not_ready(err: &windows::core::Error) -> bool {
    err.code().0 as u32 == 0x8007_0015
}

/// Windows-Zeitspanne (100-ns-Schritte) in Millisekunden.
pub fn ticks_to_ms(ticks: i64) -> u64 {
    (ticks.max(0) / 10_000) as u64
}

/// Windows-Zeitpunkt (100-ns-Schritte seit 1601) in Unix-Millisekunden.
pub fn filetime_to_unix_ms(ticks: i64) -> u64 {
    const UNIX_EPOCH_IN_MS_SINCE_1601: i64 = 11_644_473_600_000;
    (ticks / 10_000 - UNIX_EPOCH_IN_MS_SINCE_1601).max(0) as u64
}

/// Bilddaten als data-URL; ohne Angabe nehmen wir JPEG an (häufigster Fall).
pub fn data_url(mime: &str, bytes: &[u8]) -> String {
    let mime = if mime.starts_with("image/") { mime } else { "image/jpeg" };
    format!("data:{mime};base64,{}", base64::engine::general_purpose::STANDARD.encode(bytes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ticks_become_milliseconds() {
        assert_eq!(ticks_to_ms(12_345_678), 1234);
        assert_eq!(ticks_to_ms(-5), 0);
    }

    #[test]
    fn filetime_becomes_unix_time() {
        // 01.01.1970 00:00:01 UTC in 100-ns-Schritten seit 1601
        let one_second_after_epoch = 116_444_736_000_000_000 + 10_000_000;
        assert_eq!(filetime_to_unix_ms(one_second_after_epoch), 1000);
        assert_eq!(filetime_to_unix_ms(0), 0);
    }

    #[test]
    fn data_url_keeps_image_types_and_defaults_to_jpeg() {
        assert_eq!(data_url("image/png", &[1, 2, 3]), "data:image/png;base64,AQID");
        assert_eq!(data_url("", &[1, 2, 3]), "data:image/jpeg;base64,AQID");
        assert_eq!(data_url("application/octet-stream", &[]), "data:image/jpeg;base64,");
    }
}
