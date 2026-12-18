//! Befehle der Schnellsuche (Etappe 5, Teil B).

use tauri::AppHandle;

use crate::app_actions;
use crate::search_index::{self, SearchEntry};
use crate::search_window;

/// Apps und Dateien – frisch gelesen, im Hintergrund-Thread von Tauri (async).
#[tauri::command]
pub async fn search_entries() -> Vec<SearchEntry> {
    search_index::all()
}

#[tauri::command]
pub fn toggle_search(app: AppHandle) -> Result<(), String> {
    search_window::toggle(&app).inspect_err(|e| log::error!("{e}"))
}

#[tauri::command]
pub fn hide_search(app: AppHandle) -> Result<(), String> {
    search_window::hide(&app).inspect_err(|e| log::error!("{e}"))
}

/// Ergebnis öffnen (App, Datei) und die Suche schließen.
#[tauri::command]
pub fn open_search_result(app: AppHandle, path: String) -> Result<(), String> {
    search_window::hide(&app).inspect_err(|e| log::error!("{e}"))?;
    app_actions::launch(&path).inspect_err(|e| log::error!("{e}"))
}

/// Im Standard-Browser suchen – nur auf ausdrücklichen Wunsch (Enter/Klick).
#[tauri::command]
pub fn search_web(app: AppHandle, query: String) -> Result<(), String> {
    search_window::hide(&app).inspect_err(|e| log::error!("{e}"))?;
    let uri = format!("https://www.google.com/search?q={}", percent_encode(query.trim()));
    app_actions::open_uri(&uri).inspect_err(|e| log::error!("{e}"))
}

/// Text für eine Adresse kodieren (alles außer A–Z, a–z, 0–9 und -_.~ wird %XX).
pub fn percent_encode(text: &str) -> String {
    text.bytes()
        .map(|b| match b {
            b'A'..=b'Z' | b'a'..=b'z' | b'0'..=b'9' | b'-' | b'_' | b'.' | b'~' => (b as char).to_string(),
            _ => format!("%{b:02X}"),
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::percent_encode;

    #[test]
    fn kodiert_leerzeichen_umlaute_und_sonderzeichen() {
        assert_eq!(percent_encode("a b"), "a%20b");
        assert_eq!(percent_encode("ä&="), "%C3%A4%26%3D");
        assert_eq!(percent_encode("rust-lang_1.0~"), "rust-lang_1.0~");
    }
}
