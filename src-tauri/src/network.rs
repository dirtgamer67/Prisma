//! Netz- und Funk-Status fürs Kontrollzentrum: WLAN (Name, Signal), Kabel, Mobilfunk,
//! Internet ja/nein und ob WLAN-/Bluetooth-Funk an ist. Windows meldet Änderungen selbst
//! (NetworkStatusChanged, Radio.StateChanged) – kein Polling. Ereignis `network-changed`.
//! WLAN/Bluetooth an/aus schaltet NUR der Nutzer per Knopf (Befehl set_radio).

use std::sync::Mutex;

use serde::Serialize;
use tauri::{AppHandle, Emitter};
use windows::Devices::Radios::{Radio, RadioAccessStatus, RadioKind, RadioState};
use windows::Foundation::TypedEventHandler;
use windows::Networking::Connectivity::{NetworkConnectivityLevel, NetworkInformation, NetworkStatusChangedEventHandler};

pub const NETWORK_EVENT: &str = "network-changed";

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct NetworkState {
    /// "wlan", "ethernet", "mobile" oder "none"
    pub kind: &'static str,
    /// WLAN-Name (SSID)
    pub name: Option<String>,
    /// Signalbalken 0–5 (nur WLAN/Mobilfunk)
    pub signal: Option<u8>,
    /// Internet erreichbar (nicht nur lokales Netz)
    pub internet: bool,
    /// WLAN-Funk an? None = kein WLAN-Adapter
    pub wifi_on: Option<bool>,
    /// Bluetooth an? None = kein Bluetooth
    pub bluetooth_on: Option<bool>,
}

static RADIOS: Mutex<Vec<Radio>> = Mutex::new(Vec::new());
static LAST: Mutex<Option<NetworkState>> = Mutex::new(None);

/// Art der Verbindung aus den Angaben von Windows (getestet).
fn kind_of(connected: bool, wlan: bool, wwan: bool) -> &'static str {
    match (connected, wlan, wwan) {
        (false, _, _) => "none",
        (true, true, _) => "wlan",
        (true, false, true) => "mobile",
        (true, false, false) => "ethernet",
    }
}

pub fn current() -> NetworkState {
    let profile = NetworkInformation::GetInternetConnectionProfile().ok();
    let level = profile.as_ref().and_then(|p| p.GetNetworkConnectivityLevel().ok());
    let connected = level.is_some_and(|l| l != NetworkConnectivityLevel::None);
    let wlan = profile.as_ref().and_then(|p| p.IsWlanConnectionProfile().ok()).unwrap_or(false);
    let wwan = profile.as_ref().and_then(|p| p.IsWwanConnectionProfile().ok()).unwrap_or(false);
    let kind = kind_of(connected, wlan, wwan);
    let name = (kind == "wlan")
        .then(|| profile.as_ref()?.WlanConnectionProfileDetails().ok()?.GetConnectedSsid().ok())
        .flatten()
        .map(|ssid| ssid.to_string_lossy());
    let signal = matches!(kind, "wlan" | "mobile")
        .then(|| profile.as_ref()?.GetSignalBars().ok()?.Value().ok())
        .flatten();
    NetworkState {
        kind,
        name,
        signal,
        internet: level == Some(NetworkConnectivityLevel::InternetAccess),
        wifi_on: radio_on(RadioKind::WiFi),
        bluetooth_on: radio_on(RadioKind::Bluetooth),
    }
}

fn radio_on(kind: RadioKind) -> Option<bool> {
    let radios = RADIOS.lock().ok()?;
    let radio = radios.iter().find(|r| r.Kind().ok() == Some(kind))?;
    Some(radio.State().ok()? == RadioState::On)
}

/// Nur melden, was sich wirklich geändert hat (Windows feuert oft mehrfach).
fn report(app: &AppHandle) {
    let state = current();
    let Ok(mut last) = LAST.lock() else { return };
    if last.as_ref() == Some(&state) {
        return;
    }
    *last = Some(state.clone());
    if let Err(err) = app.emit(NETWORK_EVENT, state) {
        log::warn!("Netz-Ereignis nicht gesendet: {err}");
    }
}

pub fn start(app: AppHandle) {
    let spawned = std::thread::Builder::new().name("network-setup".into()).spawn(move || {
        if let Err(err) = watch(&app) {
            log::error!("Netz-Status: {err}");
        }
        report(&app);
    });
    if let Err(err) = spawned {
        log::error!("Netz-Status nicht gestartet: {err}");
    }
}

fn watch(app: &AppHandle) -> windows::core::Result<()> {
    let for_network = app.clone();
    NetworkInformation::NetworkStatusChanged(&NetworkStatusChangedEventHandler::new(move |_| {
        report(&for_network);
        Ok(())
    }))?;
    let radios = Radio::GetRadiosAsync()?.join()?;
    let mut found = Vec::new();
    for index in 0..radios.Size()? {
        let radio = radios.GetAt(index)?;
        if !matches!(radio.Kind()?, RadioKind::WiFi | RadioKind::Bluetooth) {
            continue;
        }
        let for_radio = app.clone();
        radio.StateChanged(&TypedEventHandler::new(move |_, _| {
            report(&for_radio);
            Ok(())
        }))?;
        found.push(radio);
    }
    log::info!("Netz-Status: {} Funk-Adapter beobachtet", found.len());
    if let Ok(mut radios) = RADIOS.lock() {
        *radios = found;
    }
    Ok(())
}

/// WLAN oder Bluetooth an/aus – nur auf Knopfdruck des Nutzers im Kontrollzentrum.
pub fn set_radio(kind: &str, on: bool) -> Result<NetworkState, String> {
    let kind = match kind {
        "wifi" => RadioKind::WiFi,
        "bluetooth" => RadioKind::Bluetooth,
        other => return Err(format!("Unbekannter Funk: {other}")),
    };
    let radio = {
        let radios = RADIOS.lock().map_err(|_| "Funk-Liste gesperrt".to_string())?;
        radios.iter().find(|r| r.Kind().ok() == Some(kind)).cloned().ok_or("Adapter nicht gefunden")?
    };
    let access = Radio::RequestAccessAsync().and_then(|op| op.join()).map_err(|e| format!("Funk-Zugriff: {e}"))?;
    if access != RadioAccessStatus::Allowed {
        return Err(format!("Windows erlaubt das Umschalten nicht ({access:?})"));
    }
    let target = if on { RadioState::On } else { RadioState::Off };
    let status = radio.SetStateAsync(target).and_then(|op| op.join()).map_err(|e| format!("Funk schalten: {e}"))?;
    if status != RadioAccessStatus::Allowed {
        return Err(format!("Umschalten abgelehnt ({status:?})"));
    }
    Ok(current())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_follows_windows_flags() {
        assert_eq!(kind_of(false, true, false), "none");
        assert_eq!(kind_of(true, true, false), "wlan");
        assert_eq!(kind_of(true, false, true), "mobile");
        assert_eq!(kind_of(true, false, false), "ethernet");
    }
}
