//! Befehle fürs Kontrollzentrum (Etappe 5): Lautstärke gesamt und pro App,
//! Netz-/Funk-Status, Windows-Einstellungen öffnen. Die eigentliche Arbeit machen
//! audio_volume.rs und network.rs. `async`, damit COM-Aufrufe nicht die Oberfläche blockieren.

use crate::audio_sessions::AppVolume;
use crate::audio_volume::{self, MasterVolume};
use crate::network::{self, NetworkState};
use crate::app_actions;
use crate::bluetooth::{self, BtDevice};
use crate::wifi::{self, ConnectOutcome, WifiNetwork};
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

/// Langsame Windows-Aufrufe (Suchen, Verbinden, Koppeln) nicht im Oberflächen-Takt ausführen.
async fn blocking<T: Send + 'static>(work: impl FnOnce() -> Result<T, String> + Send + 'static) -> Result<T, String> {
    tauri::async_runtime::spawn_blocking(work)
        .await
        .map_err(|e| format!("Hintergrund-Aufgabe: {e}"))?
        .inspect_err(|e| if e != "location" { log::error!("{e}") })
}

#[tauri::command]
pub async fn wifi_scan() -> Result<Vec<WifiNetwork>, String> {
    blocking(wifi::scan).await
}

#[tauri::command]
pub async fn wifi_connect(ssid: String, password: Option<String>) -> Result<ConnectOutcome, String> {
    blocking(move || wifi::connect(&ssid, password.as_deref())).await
}

#[tauri::command]
pub async fn wifi_disconnect() -> Result<(), String> {
    blocking(wifi::disconnect).await
}

#[tauri::command]
pub async fn bluetooth_devices() -> Result<Vec<BtDevice>, String> {
    blocking(bluetooth::devices).await
}

#[tauri::command]
pub async fn bluetooth_pair(id: String) -> Result<bool, String> {
    blocking(move || bluetooth::pair(&id)).await
}

#[tauri::command]
pub fn tray_icons() -> Vec<crate::tray_data::TrayItem> {
    crate::tray_host::items()
}

/// Klick auf ein Tray-Icon: "left", "right" oder "double".
#[tauri::command]
pub fn tray_click(id: String, button: String) -> Result<(), String> {
    crate::tray_click::click(&id, &button).inspect_err(|e| log::warn!("{e}"))
}

/// Klicks außerhalb des Docks melden (Ereignis `outside-click`), solange ein Panel offen ist.
#[tauri::command]
pub fn watch_outside_clicks(app: AppHandle, window: tauri::WebviewWindow, on: bool) -> Result<(), String> {
    outside_click::set_watching(&app, window.label(), on).inspect_err(|e| log::error!("{e}"))
}

/// Nur feste Seiten der Windows-Einstellungen – keine beliebigen Adressen von der Oberfläche.
#[tauri::command]
pub async fn open_settings(page: String) -> Result<(), String> {
    let uri = match page.as_str() {
        "sound" => "ms-settings:sound",
        "network" => "ms-settings:network",
        "wifi" => "ms-settings:network-wifi",
        "bluetooth" => "ms-settings:bluetooth",
        "location" => "ms-settings:privacy-location",
        "networks" => "ms-availablenetworks:",
        other => return Err(format!("Unbekannte Einstellungsseite: {other}")),
    };
    app_actions::open_uri(uri).inspect_err(|e| log::error!("{e}"))
}
