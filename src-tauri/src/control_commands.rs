//! Befehle fürs Kontrollzentrum (Etappe 5): Lautstärke gesamt und pro App,
//! Netz-/Funk-Status, Windows-Einstellungen öffnen. Die eigentliche Arbeit machen
//! audio_volume.rs und network.rs. `async`, damit COM-Aufrufe nicht die Oberfläche blockieren.

use crate::audio_sessions::AppVolume;
use crate::audio_volume::{self, MasterVolume};
use crate::network::{self, NetworkState};
use crate::app_actions;
use crate::outside_click;
use tauri::AppHandle;

#[tauri::command]
pub async fn get_master_volume() -> Result<MasterVolume, String> {
    audio_volume::master().inspect_err(|e| log::error!("{e}"))
}

#[tauri::command]
pub async fn set_master_volume(volume: Option<f32>, muted: Option<bool>) -> Result<MasterVolume, String> {
    audio_volume::set_master(volume, muted).inspect_err(|e| log::error!("{e}"))
}

#[tauri::command]
pub async fn get_app_volumes() -> Result<Vec<AppVolume>, String> {
    audio_volume::apps().inspect_err(|e| log::error!("{e}"))
}

#[tauri::command]
pub async fn set_app_volume(id: String, volume: Option<f32>, muted: Option<bool>) -> Result<Vec<AppVolume>, String> {
    audio_volume::set_app(&id, volume, muted).inspect_err(|e| log::error!("{e}"))
}

#[tauri::command]
pub async fn get_network_state() -> NetworkState {
    network::current()
}

#[tauri::command]
pub async fn set_radio(kind: String, on: bool) -> Result<NetworkState, String> {
    log::info!("Funk {kind} → {}", if on { "an" } else { "aus" });
    network::set_radio(&kind, on).inspect_err(|e| log::error!("{e}"))
}

/// Klicks außerhalb des Docks melden (Ereignis `outside-click`), solange ein Panel offen ist.
#[tauri::command]
pub fn watch_outside_clicks(app: AppHandle, on: bool) -> Result<(), String> {
    outside_click::set_watching(&app, on).inspect_err(|e| log::error!("{e}"))
}

/// Nur feste Seiten der Windows-Einstellungen – keine beliebigen Adressen von der Oberfläche.
#[tauri::command]
pub async fn open_settings(page: String) -> Result<(), String> {
    let uri = match page.as_str() {
        "sound" => "ms-settings:sound",
        "network" => "ms-settings:network",
        "wifi" => "ms-settings:network-wifi",
        "bluetooth" => "ms-settings:bluetooth",
        other => return Err(format!("Unbekannte Einstellungsseite: {other}")),
    };
    app_actions::open_uri(uri).inspect_err(|e| log::error!("{e}"))
}
