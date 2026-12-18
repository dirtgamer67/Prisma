//! Songtext-Versatz pro Lied: Passen die Zeitstempel nicht genau (z. B. lrclib-Text zur
//! Musikvideo-Fassung), schiebt man den Text im Mini-Player früher oder später.
//! Gespeichert in settings.json ("lyricsOffsets": Lied → Millisekunden).

use std::collections::BTreeMap;

/// Weiter als 10 s daneben ist kein Versatz mehr, sondern der falsche Text.
pub const MAX_OFFSET_MS: i64 = 10_000;
/// So viele Lieder merken – danach fliegt das alphabetisch erste raus (Datei bleibt klein).
pub const MAX_SONGS: usize = 300;

/// Versatz für ein Lied setzen. 0 entfernt den Eintrag. Gibt den gespeicherten Wert zurück.
pub fn set(offsets: &mut BTreeMap<String, i64>, key: &str, offset_ms: i64) -> i64 {
    let key = key.trim();
    if key.is_empty() {
        return 0;
    }
    let offset = offset_ms.clamp(-MAX_OFFSET_MS, MAX_OFFSET_MS);
    if offset == 0 {
        offsets.remove(key);
        return 0;
    }
    offsets.insert(key.to_string(), offset);
    while offsets.len() > MAX_SONGS {
        let Some(first) = offsets.keys().find(|k| k.as_str() != key).cloned() else { break };
        offsets.remove(&first);
    }
    offset
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn stores_and_removes_offsets() {
        let mut offsets = BTreeMap::new();
        assert_eq!(set(&mut offsets, "Ljr2wMSBHqU", 750), 750);
        assert_eq!(offsets.get("Ljr2wMSBHqU"), Some(&750));
        assert_eq!(set(&mut offsets, "Ljr2wMSBHqU", 0), 0);
        assert!(offsets.is_empty());
    }

    #[test]
    fn clamps_to_ten_seconds() {
        let mut offsets = BTreeMap::new();
        assert_eq!(set(&mut offsets, "a", 60_000), MAX_OFFSET_MS);
        assert_eq!(set(&mut offsets, "a", -60_000), -MAX_OFFSET_MS);
    }

    #[test]
    fn ignores_empty_keys() {
        let mut offsets = BTreeMap::new();
        assert_eq!(set(&mut offsets, "  ", 500), 0);
        assert!(offsets.is_empty());
    }

    #[test]
    fn keeps_at_most_max_songs_and_never_drops_the_new_one() {
        let mut offsets = BTreeMap::new();
        for i in 0..MAX_SONGS {
            set(&mut offsets, &format!("song{i:03}"), 250);
        }
        set(&mut offsets, "aaa-new", 500);
        assert_eq!(offsets.len(), MAX_SONGS);
        assert_eq!(offsets.get("aaa-new"), Some(&500));
    }
}
