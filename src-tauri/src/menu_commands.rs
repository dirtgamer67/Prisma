//! Befehle des Glas-Kontextmenüs im Dock (Rechtsklick auf ein Icon).

use crate::app_actions;

/// „Neues Fenster“: die App noch einmal starten (die meisten öffnen dann ein neues Fenster).
#[tauri::command]
pub fn launch_new(path: String) -> Result<(), String> {
    app_actions::launch(&path).inspect_err(|e| log::error!("{e}"))
}

/// „Dateispeicherort öffnen“: Explorer mit markierter .exe.
#[tauri::command]
pub fn show_in_folder(path: String) -> Result<(), String> {
    app_actions::show_in_folder(&path).inspect_err(|e| log::error!("{e}"))
}
