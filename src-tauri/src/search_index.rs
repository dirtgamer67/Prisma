//! Was die Schnellsuche finden kann: Apps (Startmenü-Verknüpfungen, Verknüpfungen auf dem Desktop,
//! dazu „Alle Apps“ von Windows mit Store-Apps und Spielen – `apps_folder.rs`) und Dateien
//! (zuletzt benutzt + Desktop/Dokumente/Downloads, begrenzt in Tiefe und Anzahl).
//! Wird bei jedem Öffnen der Suche frisch gelesen – das dauert nur Millisekunden,
//! und so braucht es keinen Hintergrund-Dienst, der Ordner beobachtet.

use std::collections::HashSet;
use std::os::windows::fs::MetadataExt;
use std::path::{Path, PathBuf};

use serde::Serialize;
use windows::core::GUID;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::UI::Shell::{
    FOLDERID_CommonPrograms, FOLDERID_Desktop, FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Programs,
    FOLDERID_PublicDesktop, FOLDERID_Recent, SHGetKnownFolderPath, KF_FLAG_DEFAULT,
};

/// Höchstens so viele Dateien – sonst wird die Liste träge.
const MAX_FILES: usize = 4000;
/// Ordner-Tiefe unter Desktop/Dokumente/Downloads.
const MAX_DEPTH: usize = 3;
const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
const SKIPPED_DIRS: [&str; 4] = ["node_modules", "target", "$recycle.bin", "appdata"];

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SearchEntry {
    pub name: String,
    /// Wird mit ShellExecute geöffnet (.lnk, .exe, Datei).
    pub path: String,
    /// "app" oder "file"
    pub kind: &'static str,
    /// Ordner (nur bei Dateien), zur Anzeige.
    pub folder: Option<String>,
}

pub fn all() -> Vec<SearchEntry> {
    let mut entries = apps();
    entries.extend(files());
    entries
}

fn apps() -> Vec<SearchEntry> {
    let mut found = Vec::new();
    // Verknüpfungen zuerst (bei gleichem Namen gewinnen sie – ihr Icon ist am zuverlässigsten).
    // .url = Spiele von Steam/Epic; auf dem Desktop liegen oft genau die Spiel-Verknüpfungen.
    let folders = [(&FOLDERID_Programs, 6), (&FOLDERID_CommonPrograms, 6), (&FOLDERID_Desktop, 0), (&FOLDERID_PublicDesktop, 0)];
    for (id, depth) in folders {
        if let Some(dir) = known_folder(id) {
            walk(&dir, depth, &mut |path| {
                let name = stem(path);
                if is_shortcut(path) && is_listed_app(&name) {
                    found.push(SearchEntry { name, path: path.to_string_lossy().into(), kind: "app", folder: None });
                }
                found.len() < MAX_FILES
            });
        }
    }
    // Store-Apps und alles andere, was das Windows-Startmenü unter „Alle Apps“ zeigt.
    found.extend(
        crate::apps_folder::cached()
            .into_iter()
            .filter(|(name, _)| is_listed_app(name))
            .map(|(name, path)| SearchEntry { name, path, kind: "app", folder: None }),
    );
    dedupe(found)
}

fn is_shortcut(path: &Path) -> bool {
    has_ext(path, "lnk") || has_ext(path, "url")
}

fn files() -> Vec<SearchEntry> {
    let mut found = Vec::new();
    let push = |path: &Path, found: &mut Vec<SearchEntry>| {
        let folder = path.parent().map(|p| p.to_string_lossy().into_owned());
        found.push(SearchEntry { name: file_name(path), path: path.to_string_lossy().into(), kind: "file", folder });
    };
    // Zuletzt benutzt: Verknüpfungen im Recent-Ordner (Name ohne „.lnk“).
    if let Some(dir) = known_folder(&FOLDERID_Recent) {
        walk(&dir, 0, &mut |path| {
            if has_ext(path, "lnk") {
                found.push(SearchEntry { name: stem(path), path: path.to_string_lossy().into(), kind: "file", folder: Some("Zuletzt verwendet".into()) });
            }
            true
        });
    }
    for id in [&FOLDERID_Desktop, &FOLDERID_Documents, &FOLDERID_Downloads] {
        if let Some(dir) = known_folder(id) {
            walk(&dir, MAX_DEPTH, &mut |path| {
                if !is_shortcut(path) && !has_ext(path, "ini") {
                    push(path, &mut found);
                }
                found.len() < MAX_FILES
            });
        }
    }
    dedupe(found)
}

/// Dateien unter `dir` (bis `depth` Unterordner tief) an `visit` geben; `visit` → false = aufhören.
fn walk(dir: &Path, depth: usize, visit: &mut dyn FnMut(&Path) -> bool) -> bool {
    let Ok(entries) = std::fs::read_dir(dir) else { return true };
    for entry in entries.flatten() {
        let path = entry.path();
        let Ok(meta) = entry.metadata() else { continue };
        if meta.file_attributes() & FILE_ATTRIBUTE_HIDDEN != 0 || file_name(&path).starts_with('.') {
            continue;
        }
        if meta.is_dir() {
            let skip = SKIPPED_DIRS.contains(&file_name(&path).to_lowercase().as_str());
            if depth > 0 && !skip && !walk(&path, depth - 1, visit) {
                return false;
            }
        } else if !visit(&path) {
            return false;
        }
    }
    true
}

/// Ordner „Dokumente“ (auch wenn er z. B. nach OneDrive verschoben ist).
pub fn documents_dir() -> Option<PathBuf> {
    known_folder(&FOLDERID_Documents)
}

fn known_folder(id: &GUID) -> Option<PathBuf> {
    // SAFETY: id zeigt auf eine gültige GUID; der Text wird nach dem Kopieren freigegeben.
    unsafe {
        let raw = SHGetKnownFolderPath(id, KF_FLAG_DEFAULT, None).ok()?;
        let path = raw.to_string().ok();
        CoTaskMemFree(Some(raw.0 as *const _));
        path.map(PathBuf::from)
    }
}

fn file_name(path: &Path) -> String {
    path.file_name().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn stem(path: &Path) -> String {
    path.file_stem().map(|n| n.to_string_lossy().into_owned()).unwrap_or_default()
}

fn has_ext(path: &Path, ext: &str) -> bool {
    path.extension().is_some_and(|e| e.eq_ignore_ascii_case(ext))
}

/// Deinstallations- und Hilfe-Verknüpfungen will niemand suchen.
pub fn is_listed_app(name: &str) -> bool {
    let lower = name.to_lowercase();
    !name.is_empty() && !["uninstall", "deinstall", "readme", "liesmich"].iter().any(|word| lower.contains(word))
}

/// Gleicher Name (Groß/klein egal) bei Apps bzw. gleicher Pfad bei Dateien nur einmal.
pub fn dedupe(entries: Vec<SearchEntry>) -> Vec<SearchEntry> {
    let mut seen = HashSet::new();
    entries
        .into_iter()
        .filter(|e| seen.insert(if e.kind == "app" { e.name.to_lowercase() } else { e.path.to_lowercase() }))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn entry(name: &str, path: &str, kind: &'static str) -> SearchEntry {
        SearchEntry { name: name.into(), path: path.into(), kind, folder: None }
    }

    #[test]
    fn deinstallieren_und_hilfe_werden_ausgeblendet() {
        assert!(is_listed_app("Firefox"));
        assert!(!is_listed_app("Uninstall Node.js"));
        assert!(!is_listed_app("Steam deinstallieren"));
        assert!(!is_listed_app("ReadMe"));
        assert!(!is_listed_app(""));
    }

    #[test]
    fn doppelte_apps_nach_name_und_dateien_nach_pfad() {
        let list = vec![
            entry("Discord", "a.lnk", "app"),
            entry("discord", "b.lnk", "app"),
            entry("x.txt", "C:\\x.txt", "file"),
            entry("x.txt", "C:\\X.TXT", "file"),
            entry("x.txt", "D:\\x.txt", "file"),
        ];
        let names: Vec<_> = dedupe(list).into_iter().map(|e| e.path).collect();
        assert_eq!(names, ["a.lnk", "C:\\x.txt", "D:\\x.txt"]);
    }
}
