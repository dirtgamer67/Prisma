//! Reine Logik für den Musik-Stand (ohne Windows, gut testbar):
//! - Firefox-Erweiterung und Windows-Medienschnittstelle zusammenführen
//! - entscheiden, ob sich etwas so geändert hat, dass die Oberfläche es wissen muss

use serde::Deserialize;

use crate::media_info::MediaInfo;

/// Quelle-Kennung, wenn die Daten von der Firefox-Erweiterung kommen.
pub const EXTENSION_SOURCE: &str = "firefox-extension";
/// Ab so viel Abweichung zwischen weitergerechneter und gemeldeter Position melden wir neu.
/// Klein, weil das Musikvideo auf unter 0,1 s genau laufen soll; Messrauschen liegt bei ~20 ms.
const DRIFT_MS: u64 = 80;

/// Was die Erweiterung von music.youtube.com meldet.
#[derive(Debug, Clone, PartialEq, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct ExtensionTrack {
    pub title: String,
    #[serde(default)]
    pub artist: String,
    #[serde(default)]
    pub album: String,
    #[serde(default)]
    pub video_id: Option<String>,
    /// Passendes Musikvideo (die Erweiterung sucht es bei YT Music), sonst None.
    #[serde(default)]
    pub music_video_id: Option<String>,
    /// Musikvideo des nächsten Lieds (zum Vorladen), sonst None.
    #[serde(default)]
    pub next_music_video_id: Option<String>,
    /// Zufallsmix an (Attribut `shuffle-on` der YT-Music-Leiste).
    #[serde(default)]
    pub shuffle: Option<bool>,
    /// Wiederholen-Modus der YT-Music-Leiste: "NONE", "ALL" oder "ONE".
    #[serde(default)]
    pub repeat: Option<String>,
    /// Position in ms zum Zeitpunkt `sent_at_ms`.
    pub position_ms: f64,
    pub duration_ms: Option<f64>,
    pub paused: bool,
    /// Unix-Zeit (ms) der Messung – gleicher Rechner, also gleiche Uhr wie das Dock.
    pub sent_at_ms: f64,
}

/// Erweiterung und Windows-Medienschnittstelle zusammenführen.
/// Die Erweiterung gewinnt (genauere Position), außer sie ist pausiert und
/// eine andere App spielt gerade.
pub fn merge(windows: Option<MediaInfo>, extension: Option<&ExtensionTrack>) -> Option<MediaInfo> {
    let Some(ext) = extension.filter(|e| !e.title.is_empty()) else {
        return windows;
    };
    if ext.paused && windows.as_ref().is_some_and(|w| w.playing && w.title != ext.title) {
        return windows;
    }
    // Das Cover liefert Firefox über die Windows-Schnittstelle – nur nehmen, wenn es zum Titel passt.
    let cover = windows.filter(|w| w.title.eq_ignore_ascii_case(&ext.title)).and_then(|w| w.cover);
    Some(MediaInfo {
        source: EXTENSION_SOURCE.into(),
        title: ext.title.clone(),
        artist: ext.artist.clone(),
        album: ext.album.clone(),
        playing: !ext.paused,
        position_ms: Some(to_ms(ext.position_ms)),
        position_at_ms: Some(to_ms(ext.sent_at_ms)),
        duration_ms: ext.duration_ms.filter(|d| d.is_finite() && *d > 0.0).map(to_ms),
        can_next: true,
        can_previous: true,
        cover,
        video_id: ext.video_id.clone(),
        music_video_id: ext.music_video_id.clone(),
        next_music_video_id: ext.next_music_video_id.clone(),
        shuffle: ext.shuffle,
        repeat: ext.repeat.clone().filter(|mode| matches!(mode.as_str(), "NONE" | "ALL" | "ONE")),
    })
}

fn to_ms(value: f64) -> u64 {
    if value.is_finite() && value > 0.0 { value.round() as u64 } else { 0 }
}

/// Muss die Oberfläche den neuen Stand bekommen? Nein, wenn nur die Position
/// weitergelaufen ist, wie die Oberfläche es ohnehin selbst ausrechnet.
pub fn is_significant(previous: Option<&MediaInfo>, next: Option<&MediaInfo>) -> bool {
    let (Some(a), Some(b)) = (previous, next) else {
        return previous.is_some() != next.is_some();
    };
    let same_details = a.source == b.source
        && a.title == b.title
        && a.artist == b.artist
        && a.album == b.album
        && a.playing == b.playing
        && a.duration_ms == b.duration_ms
        && a.can_next == b.can_next
        && a.can_previous == b.can_previous
        && a.cover == b.cover
        && a.video_id == b.video_id
        && a.music_video_id == b.music_video_id
        && a.next_music_video_id == b.next_music_video_id
        && a.shuffle == b.shuffle
        && a.repeat == b.repeat;
    if !same_details {
        return true;
    }
    match (predicted_position(a, b.position_at_ms), b.position_ms) {
        (Some(expected), Some(actual)) => expected.abs_diff(actual) > DRIFT_MS,
        (None, None) => false,
        _ => true,
    }
}

/// Wo müsste die Wiedergabe laut altem Stand zum Zeitpunkt `at` sein?
fn predicted_position(info: &MediaInfo, at: Option<u64>) -> Option<u64> {
    let (position, since, at) = (info.position_ms?, info.position_at_ms?, at?);
    Some(if info.playing { position + at.saturating_sub(since) } else { position })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn windows_info(title: &str, playing: bool) -> MediaInfo {
        MediaInfo {
            source: "app".into(),
            title: title.into(),
            artist: "Band".into(),
            playing,
            cover: Some("data:image/png;base64,AA".into()),
            ..Default::default()
        }
    }

    fn ext(title: &str, paused: bool) -> ExtensionTrack {
        ExtensionTrack {
            title: title.into(),
            artist: "Band".into(),
            album: String::new(),
            video_id: Some("abc".into()),
            music_video_id: Some("mv1".into()),
            next_music_video_id: Some("mv2".into()),
            shuffle: Some(true),
            repeat: Some("ALL".into()),
            position_ms: 12_345.6,
            duration_ms: Some(200_000.0),
            paused,
            sent_at_ms: 1_000_000.0,
        }
    }

    #[test]
    fn extension_wins_and_borrows_the_matching_cover() {
        let merged = merge(Some(windows_info("Lied", true)), Some(&ext("Lied", false))).unwrap();
        assert_eq!(merged.source, EXTENSION_SOURCE);
        assert_eq!(merged.position_ms, Some(12_346));
        assert_eq!(merged.position_at_ms, Some(1_000_000));
        assert_eq!(merged.video_id.as_deref(), Some("abc"));
        assert_eq!(merged.music_video_id.as_deref(), Some("mv1"));
        assert_eq!(merged.next_music_video_id.as_deref(), Some("mv2"));
        assert!(merged.cover.is_some());
    }

    #[test]
    fn shuffle_and_repeat_come_from_the_extension() {
        let merged = merge(None, Some(&ext("Lied", false))).unwrap();
        assert_eq!(merged.shuffle, Some(true));
        assert_eq!(merged.repeat.as_deref(), Some("ALL"));
        let mut odd = ext("Lied", false);
        odd.repeat = Some("<script>".into());
        assert_eq!(merge(None, Some(&odd)).unwrap().repeat, None);
        // Umschalten muss bei der Oberfläche ankommen.
        let mut toggled = merged.clone();
        toggled.shuffle = Some(false);
        assert!(is_significant(Some(&merged), Some(&toggled)));
    }

    #[test]
    fn cover_of_another_song_is_not_used() {
        let merged = merge(Some(windows_info("Anderes", false)), Some(&ext("Lied", false))).unwrap();
        assert_eq!(merged.cover, None);
    }

    #[test]
    fn paused_extension_yields_to_another_playing_app() {
        let merged = merge(Some(windows_info("Spotify-Lied", true)), Some(&ext("Lied", true))).unwrap();
        assert_eq!(merged.title, "Spotify-Lied");
    }

    #[test]
    fn without_extension_windows_data_stays() {
        assert_eq!(merge(Some(windows_info("Lied", true)), None).unwrap().source, "app");
        assert_eq!(merge(None, None), None);
    }

    #[test]
    fn broken_numbers_do_not_crash() {
        let mut track = ext("Lied", false);
        track.position_ms = f64::NAN;
        track.duration_ms = Some(f64::INFINITY);
        let merged = merge(None, Some(&track)).unwrap();
        assert_eq!(merged.position_ms, Some(0));
        assert_eq!(merged.duration_ms, None);
    }

    fn at(position: u64, at: u64, playing: bool) -> MediaInfo {
        MediaInfo { title: "Lied".into(), playing, position_ms: Some(position), position_at_ms: Some(at), ..Default::default() }
    }

    #[test]
    fn steady_playback_is_not_significant() {
        // 1 s später, 1 s weiter: genau wie vorhergesagt.
        assert!(!is_significant(Some(&at(10_000, 0, true)), Some(&at(11_050, 1_000, true))));
    }

    #[test]
    fn seeking_and_pausing_are_significant() {
        assert!(is_significant(Some(&at(10_000, 0, true)), Some(&at(40_000, 1_000, true))));
        assert!(is_significant(Some(&at(10_000, 0, true)), Some(&at(11_000, 1_000, false))));
        assert!(is_significant(None, Some(&at(0, 0, true))));
        assert!(!is_significant(None, None));
    }

    #[test]
    fn new_title_is_significant() {
        let mut other = at(11_000, 1_000, true);
        other.title = "Anderes".into();
        assert!(is_significant(Some(&at(10_000, 0, true)), Some(&other)));
    }
}
