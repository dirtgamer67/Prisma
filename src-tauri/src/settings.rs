//! Einstellungen: `%APPDATA%\prisma\settings.json`
//!
//! Beispiel:
//! ```json
//! { "version": 1, "replaceTaskbar": true,
//!   "pinned": [ { "name": "Explorer", "path": "C:\\Windows\\explorer.exe" } ] }
//! ```

use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;
use std::fs;
use std::path::Path;

use crate::paths;

pub const SETTINGS_VERSION: u32 = 1;

/// Eine angepinnte App im Dock.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct PinnedApp {
    pub name: String,
    pub path: String,
}

/// Alle Einstellungen. `#[serde(default)]` heißt: fehlt ein Feld in der
/// Datei, wird der Standardwert genommen, statt abzubrechen.
#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Settings {
    pub version: u32,
    pub pinned: Vec<PinnedApp>,
    /// Windows-Taskleiste (Hauptbildschirm) ausblenden und durch das Dock ersetzen.
    pub replace_taskbar: bool,
    /// Unten Platz für das Dock freihalten (maximierte Fenster enden über dem Dock).
    /// Aus: Fenster behalten den ganzen Bildschirm und werden beim Start nicht verschoben.
    pub reserve_dock_space: bool,
    /// Songtexte von lrclib.net laden (schickt Titel und Interpret dorthin).
    pub lyrics: bool,
    /// Musikvideo als Desktop-Hintergrund (YouTube-Player, nur mit Firefox-Erweiterung).
    /// Wird über den Video-Knopf im Musik-Widget umgeschaltet.
    pub music_video: bool,
    /// Songtext anzeigen (Musik-Modus und Widget). Umschalten über den Knopf im Mini-Player.
    pub show_lyrics: bool,
    /// Songtext-Versatz pro Lied (Video-ID oder „Interpret␟Titel“ → ms), siehe lyrics_offset.rs.
    pub lyrics_offsets: BTreeMap<String, i64>,
    /// Tray-Icons im Dock zeigen (eigenes Shell_TrayWnd, siehe tray_host.rs). Nur mit replaceTaskbar.
    pub tray_icons: bool,
    /// Dock-Rand pulsiert zur Musik (hört per Loopback mit, nur solange Musik spielt).
    pub visualizer: bool,
    /// Echtes Glas: Bildschirm mitlesen und das Glas selbst zeichnen (hyperglass/). Prisma ist
    /// dann auf Screenshots/Aufnahmen nicht zu sehen. Gilt nach einem Neustart.
    pub real_glass: bool,
    /// Jarvis (Sprachassistent in Dokumente\Jarvis) als Kugel im Dock, siehe jarvis.rs. Gilt nach Neustart.
    pub jarvis: bool,
    /// Optik des Docks (siehe theme.rs).
    pub theme: crate::theme::Theme,
}

impl Default for Settings {
    fn default() -> Self {
        Self { version: SETTINGS_VERSION, pinned: Vec::new(), replace_taskbar: true, reserve_dock_space: false, lyrics: true, music_video: true, show_lyrics: true, lyrics_offsets: BTreeMap::new(), tray_icons: true, visualizer: true, real_glass: true, jarvis: true, theme: crate::theme::Theme::default() }
    }
}

impl Settings {
    /// Startwerte beim allerersten Start: ein paar Apps, die es fast überall gibt.
    pub fn with_default_apps() -> Self {
        let candidates = [
            ("Explorer", r"C:\Windows\explorer.exe"),
            ("Firefox", r"C:\Program Files\Mozilla Firefox\firefox.exe"),
            ("Edge", r"C:\Program Files (x86)\Microsoft\Edge\Application\msedge.exe"),
        ];
        let pinned = candidates
            .iter()
            .filter(|(_, path)| Path::new(path).exists())
            .map(|(name, path)| PinnedApp { name: (*name).into(), path: (*path).into() })
            .collect();
        Self { pinned, ..Self::default() }
    }

    pub fn is_pinned(&self, path: &str) -> bool {
        self.pinned.iter().any(|app| paths::same_path(&app.path, path))
    }

    /// Pinnt eine App an. Gibt `false` zurück, wenn sie schon angepinnt war.
    pub fn pin(&mut self, app: PinnedApp) -> bool {
        if self.is_pinned(&app.path) {
            return false;
        }
        self.pinned.push(app);
        true
    }

    /// Löst eine App. Gibt `false` zurück, wenn sie gar nicht angepinnt war.
    pub fn unpin(&mut self, path: &str) -> bool {
        let before = self.pinned.len();
        self.pinned.retain(|app| !paths::same_path(&app.path, path));
        self.pinned.len() != before
    }
}

/// Lädt die Einstellungen. Gibt es noch keine Datei, wird eine mit
/// Startwerten angelegt. Ist die Datei kaputt, wird sie gesichert
/// (`settings.broken.json`) und durch Startwerte ersetzt – nie still verworfen.
pub fn load_or_create(file: &Path) -> Settings {
    if !file.exists() {
        log::info!("Keine Einstellungen gefunden, lege {} an", file.display());
        let settings = Settings::with_default_apps();
        save_logged(file, &settings);
        return settings;
    }

    let text = match fs::read_to_string(file) {
        Ok(text) => text,
        Err(err) => {
            // Lesefehler (z. B. gesperrt): Datei NICHT überschreiben.
            log::error!("Einstellungen nicht lesbar ({}): {err}", file.display());
            return Settings::with_default_apps();
        }
    };

    match serde_json::from_str::<Settings>(&text) {
        Ok(settings) => settings,
        Err(err) => {
            log::error!("Einstellungen fehlerhaft ({}): {err}", file.display());
            let backup = file.with_extension("broken.json");
            match fs::copy(file, &backup) {
                Ok(_) => log::warn!("Kaputte Einstellungen gesichert als {}", backup.display()),
                Err(err) => log::error!("Sicherung {} fehlgeschlagen: {err}", backup.display()),
            }
            let settings = Settings::with_default_apps();
            save_logged(file, &settings);
            settings
        }
    }
}

/// Speichert sicher: erst in eine Hilfsdatei schreiben, dann umbenennen.
/// So bleibt bei einem Absturz mitten im Schreiben die alte Datei heil.
pub fn save(file: &Path, settings: &Settings) -> Result<(), String> {
    if let Some(dir) = file.parent() {
        fs::create_dir_all(dir).map_err(|e| format!("Ordner {} nicht anlegbar: {e}", dir.display()))?;
    }
    let json = serde_json::to_string_pretty(settings)
        .map_err(|e| format!("Einstellungen nicht umwandelbar: {e}"))?;
    let tmp = file.with_extension("json.tmp");
    fs::write(&tmp, json).map_err(|e| format!("{} nicht schreibbar: {e}", tmp.display()))?;
    fs::rename(&tmp, file).map_err(|e| format!("{} nicht ersetzbar: {e}", file.display()))?;
    Ok(())
}

fn save_logged(file: &Path, settings: &Settings) {
    if let Err(err) = save(file, settings) {
        log::error!("{err}");
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn app(name: &str, path: &str) -> PinnedApp {
        PinnedApp { name: name.into(), path: path.into() }
    }

    #[test]
    fn missing_file_is_created() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("sub").join("settings.json");
        let settings = load_or_create(&file);
        assert!(file.exists());
        assert_eq!(settings.version, SETTINGS_VERSION);
    }

    #[test]
    fn save_and_load_roundtrip() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        let mut settings = Settings::default();
        settings.pin(app("Test", r"C:\test.exe"));
        save(&file, &settings).unwrap();
        assert_eq!(load_or_create(&file), settings);
    }

    #[test]
    fn broken_file_is_backed_up() {
        let dir = tempfile::tempdir().unwrap();
        let file = dir.path().join("settings.json");
        fs::write(&file, "{ das ist kein json").unwrap();
        let settings = load_or_create(&file);
        assert_eq!(settings.version, SETTINGS_VERSION);
        let backup = dir.path().join("settings.broken.json");
        assert_eq!(fs::read_to_string(backup).unwrap(), "{ das ist kein json");
    }

    #[test]
    fn missing_fields_use_defaults() {
        let settings: Settings = serde_json::from_str("{}").unwrap();
        assert_eq!(settings, Settings::default());
        assert!(settings.replace_taskbar, "Etappe 2: Taskleiste wird standardmäßig ersetzt");
    }

    #[test]
    fn replace_taskbar_can_be_switched_off() {
        let settings: Settings = serde_json::from_str(r#"{ "replaceTaskbar": false }"#).unwrap();
        assert!(!settings.replace_taskbar);
    }

    #[test]
    fn music_video_is_on_by_default_and_can_be_switched_off() {
        assert!(serde_json::from_str::<Settings>("{}").unwrap().music_video);
        assert!(!serde_json::from_str::<Settings>(r#"{ "musicVideo": false }"#).unwrap().music_video);
    }

    #[test]
    fn shown_lyrics_are_on_by_default_and_can_be_switched_off() {
        assert!(serde_json::from_str::<Settings>("{}").unwrap().show_lyrics);
        assert!(!serde_json::from_str::<Settings>(r#"{ "showLyrics": false }"#).unwrap().show_lyrics);
    }

    #[test]
    fn lyrics_are_on_by_default_and_can_be_switched_off() {
        let settings: Settings = serde_json::from_str("{}").unwrap();
        assert!(settings.lyrics);
        let off: Settings = serde_json::from_str(r#"{ "lyrics": false }"#).unwrap();
        assert!(!off.lyrics);
    }

    #[test]
    fn dock_space_is_not_reserved_by_default() {
        let settings: Settings = serde_json::from_str("{}").unwrap();
        assert!(!settings.reserve_dock_space, "sonst verschieben sich Fenster beim Start");
        let on: Settings = serde_json::from_str(r#"{ "reserveDockSpace": true }"#).unwrap();
        assert!(on.reserve_dock_space);
    }

    #[test]
    fn pin_and_unpin_ignore_case() {
        let mut settings = Settings::default();
        assert!(settings.pin(app("A", r"C:\A.exe")));
        assert!(!settings.pin(app("A", r"c:\a.EXE")), "doppelt angepinnt");
        assert!(settings.unpin(r"C:/a.exe"));
        assert!(settings.pinned.is_empty());
        assert!(!settings.unpin(r"C:\a.exe"));
    }
}
