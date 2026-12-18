//! Lautstärke pro App: Windows meldet Ton-„Sitzungen“ – eine App kann mehrere haben
//! (Firefox z. B. pro Tab-Prozess). Hier werden sie pro App zusammengefasst.
//! Reine Logik ohne Windows-Aufrufe, getestet. Die Windows-Seite steht in audio_volume.rs.

use serde::Serialize;

/// Eine Sitzung, wie Windows sie meldet.
#[derive(Debug, Clone, PartialEq)]
pub struct RawSession {
    pub pid: u32,
    /// Pfad der .exe (None = nicht lesbar, z. B. Admin-Prozess).
    pub path: Option<String>,
    /// Windows-Systemklänge (eigene Sitzung ohne App).
    pub system: bool,
    /// 0.0 bis 1.0
    pub volume: f32,
    pub muted: bool,
}

/// Eine Zeile im Kontrollzentrum.
#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct AppVolume {
    /// Schlüssel zum Wiederfinden beim Einstellen (siehe `session_key`).
    pub id: String,
    pub name: String,
    /// Für das Icon (Befehl get_icon); None bei Systemklängen.
    pub path: Option<String>,
    pub volume: f32,
    pub muted: bool,
}

pub const SYSTEM_KEY: &str = "system";

/// Gleicher Schlüssel = gleiche Zeile (Groß/Kleinschreibung im Pfad egal).
pub fn session_key(session: &RawSession) -> String {
    if session.system {
        SYSTEM_KEY.to_string()
    } else if let Some(path) = &session.path {
        path.to_lowercase()
    } else {
        format!("pid:{}", session.pid)
    }
}

/// Sitzungen pro App zusammenfassen: Lautstärke = die lauteste, stumm nur wenn alle stumm.
/// Sortiert nach Name, Systemklänge zuletzt.
pub fn group(sessions: &[RawSession], name_of: impl Fn(&str) -> String) -> Vec<AppVolume> {
    let mut apps: Vec<AppVolume> = Vec::new();
    for session in sessions {
        let id = session_key(session);
        let volume = session.volume.clamp(0.0, 1.0);
        if let Some(app) = apps.iter_mut().find(|app| app.id == id) {
            app.volume = app.volume.max(volume);
            app.muted &= session.muted;
            continue;
        }
        let name = match (&session.path, session.system) {
            (_, true) => "Systemklänge".to_string(),
            (Some(path), false) => name_of(path),
            (None, false) => "Unbekannte App".to_string(),
        };
        apps.push(AppVolume { id, name, path: session.path.clone().filter(|_| !session.system), volume, muted: session.muted });
    }
    apps.sort_by_key(|app| (app.id == SYSTEM_KEY, app.name.to_lowercase()));
    apps
}

#[cfg(test)]
mod tests {
    use super::*;

    fn session(pid: u32, path: Option<&str>, volume: f32, muted: bool) -> RawSession {
        RawSession { pid, path: path.map(str::to_string), system: false, volume, muted }
    }

    fn name_of(path: &str) -> String {
        path.rsplit('\\').next().unwrap_or(path).trim_end_matches(".exe").to_string()
    }

    #[test]
    fn several_sessions_of_one_app_become_one_row() {
        let apps = group(
            &[
                session(1, Some(r"C:\Firefox\firefox.exe"), 0.4, false),
                session(2, Some(r"C:\FIREFOX\Firefox.exe"), 0.8, true),
            ],
            name_of,
        );
        assert_eq!(apps.len(), 1);
        assert_eq!(apps[0].volume, 0.8);
        assert!(!apps[0].muted, "nur stumm, wenn alle Sitzungen stumm sind");
    }

    #[test]
    fn system_sounds_last_others_by_name() {
        let mut system = session(0, None, 1.0, false);
        system.system = true;
        let apps = group(
            &[system, session(5, Some(r"C:\x\steam.exe"), 0.5, false), session(6, Some(r"C:\y\Discord.exe"), 0.5, false)],
            name_of,
        );
        let names: Vec<_> = apps.iter().map(|app| app.name.as_str()).collect();
        assert_eq!(names, ["Discord", "steam", "Systemklänge"]);
        assert_eq!(apps[2].path, None);
    }

    #[test]
    fn unreadable_process_gets_own_row_and_volume_is_clamped() {
        let apps = group(&[session(42, None, 1.7, false)], name_of);
        assert_eq!(apps[0].id, "pid:42");
        assert_eq!(apps[0].name, "Unbekannte App");
        assert_eq!(apps[0].volume, 1.0);
    }
}
