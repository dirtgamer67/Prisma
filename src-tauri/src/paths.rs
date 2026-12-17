//! Wo Prisma seine Dateien ablegt, und wie wir .exe-Pfade vergleichen.

use std::path::PathBuf;

/// `%APPDATA%\prisma` – hier liegen Einstellungen und Logs.
pub fn prisma_dir() -> PathBuf {
    match std::env::var_os("APPDATA") {
        Some(appdata) => PathBuf::from(appdata).join("prisma"),
        // Sollte unter Windows nie passieren; dann wenigstens im Temp-Ordner.
        None => std::env::temp_dir().join("prisma"),
    }
}

/// `%APPDATA%\prisma\settings.json`
pub fn settings_file() -> PathBuf {
    prisma_dir().join("settings.json")
}

/// `%APPDATA%\prisma\logs`
pub fn logs_dir() -> PathBuf {
    prisma_dir().join("logs")
}

/// Macht einen Pfad vergleichbar: Windows unterscheidet bei Pfaden
/// nicht zwischen Groß- und Kleinschreibung, und `/` ist dasselbe wie `\`.
pub fn normalize(path: &str) -> String {
    path.trim().replace('/', "\\").to_lowercase()
}

/// Zeigen zwei Pfade auf dieselbe Datei?
pub fn same_path(a: &str, b: &str) -> bool {
    normalize(a) == normalize(b)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_path_ignores_case_and_slashes() {
        assert!(same_path("C:/Windows/Explorer.EXE", "c:\\windows\\explorer.exe"));
        assert!(!same_path("C:\\a.exe", "C:\\b.exe"));
    }
}
