//! WLAN-Netze in der Nähe suchen und verbinden (Liste im Kontrollzentrum).
//! Nur auf Klick des Nutzers: Suchen dauert ein paar Sekunden und braucht unter
//! Windows 11 den Standortzugriff für Desktop-Apps (den ändern wir nie selbst).

use std::collections::HashMap;
use std::sync::Mutex;

use serde::Serialize;
use windows::core::HSTRING;
use windows::Devices::WiFi::{WiFiAccessStatus, WiFiAdapter, WiFiConnectionStatus, WiFiReconnectionKind};
use windows::Networking::Connectivity::NetworkAuthenticationType;
use windows::Security::Credentials::PasswordCredential;

/// Adapter der letzten Suche – sein Bericht enthält die gefundenen Netze zum Verbinden.
static ADAPTER: Mutex<Option<WiFiAdapter>> = Mutex::new(None);

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct WifiNetwork {
    pub ssid: String,
    /// 0–4
    pub signal: u8,
    pub secured: bool,
    pub connected: bool,
}

/// Ergebnis eines Verbindungsversuchs für die Oberfläche.
#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub enum ConnectOutcome {
    Connected,
    NeedsPassword,
    Failed,
}

pub fn scan() -> Result<Vec<WifiNetwork>, String> {
    crate::audio_volume::ensure_com();
    let access = WiFiAdapter::RequestAccessAsync().and_then(|op| op.join()).map_err(|e| format!("WLAN-Zugriff: {e}"))?;
    if access != WiFiAccessStatus::Allowed {
        return Err("location".into()); // Oberfläche zeigt: Standortzugriff nötig
    }
    let adapters = WiFiAdapter::FindAllAdaptersAsync().and_then(|op| op.join()).map_err(|e| format!("WLAN-Adapter: {e}"))?;
    let adapter = adapters.GetAt(0).map_err(|_| "Kein WLAN-Adapter".to_string())?;
    adapter.ScanAsync().and_then(|op| op.join()).map_err(|e| {
        log::warn!("WLAN-Suche: {e}");
        "location".to_string() // meist: Standortzugriff für Desktop-Apps ist aus
    })?;
    let mut raw = Vec::new();
    for network in adapter.NetworkReport().and_then(|r| r.AvailableNetworks()).map_err(|e| format!("WLAN-Liste: {e}"))? {
        let ssid = network.Ssid().map(|s| s.to_string_lossy()).unwrap_or_default();
        let open = network
            .SecuritySettings()
            .and_then(|s| s.NetworkAuthenticationType())
            .is_ok_and(|t| t == NetworkAuthenticationType::Open80211 || t == NetworkAuthenticationType::None);
        raw.push((ssid, network.SignalBars().unwrap_or(0), !open));
    }
    if let Ok(mut slot) = ADAPTER.lock() {
        *slot = Some(adapter);
    }
    let connected = crate::network::current().name;
    Ok(merge(raw, connected.as_deref()))
}

/// Mit einem Netz der letzten Suche verbinden (Passwort nur, wenn nötig).
#[allow(dead_code)] // Passwort-Weg bleibt für ein späteres eigenes Eingabefenster
pub fn connect(ssid: &str, password: Option<&str>) -> Result<ConnectOutcome, String> {
    crate::audio_volume::ensure_com();
    let adapter = ADAPTER.lock().ok().and_then(|a| a.clone()).ok_or("Erst nach Netzen suchen")?;
    let networks = adapter.NetworkReport().and_then(|r| r.AvailableNetworks()).map_err(|e| format!("WLAN-Liste: {e}"))?;
    let network = networks
        .into_iter()
        .filter(|n| n.Ssid().is_ok_and(|s| s.to_string_lossy() == ssid))
        .max_by_key(|n| n.SignalBars().unwrap_or(0))
        .ok_or_else(|| format!("Netz „{ssid}“ nicht mehr gefunden"))?;
    let kind = WiFiReconnectionKind::Automatic;
    let result = match password {
        Some(password) => {
            let credential = PasswordCredential::new().map_err(|e| format!("Passwort: {e}"))?;
            credential.SetPassword(&HSTRING::from(password)).map_err(|e| format!("Passwort: {e}"))?;
            adapter.ConnectWithPasswordCredentialAsync(&network, kind, &credential)
        }
        None => adapter.ConnectAsync(&network, kind),
    };
    let status = result
        .and_then(|op| op.join())
        .and_then(|r| r.ConnectionStatus())
        .map_err(|e| format!("WLAN verbinden: {e}"))?;
    log::info!("WLAN „{ssid}“: {status:?}");
    Ok(match status {
        WiFiConnectionStatus::Success => ConnectOutcome::Connected,
        WiFiConnectionStatus::InvalidCredential => ConnectOutcome::NeedsPassword,
        _ => ConnectOutcome::Failed,
    })
}

pub fn disconnect() -> Result<(), String> {
    let adapter = ADAPTER.lock().ok().and_then(|a| a.clone()).ok_or("Erst nach Netzen suchen")?;
    adapter.Disconnect().map_err(|e| format!("WLAN trennen: {e}"))
}

/// Ein Eintrag pro Name (stärkster Zugangspunkt), versteckte Netze weg;
/// das verbundene zuerst, dann nach Signal, dann nach Name.
pub fn merge(raw: Vec<(String, u8, bool)>, connected: Option<&str>) -> Vec<WifiNetwork> {
    let mut by_name: HashMap<String, WifiNetwork> = HashMap::new();
    for (ssid, signal, secured) in raw.into_iter().filter(|(ssid, ..)| !ssid.trim().is_empty()) {
        let entry = by_name.entry(ssid.clone()).or_insert(WifiNetwork { connected: connected == Some(ssid.as_str()), ssid, signal, secured });
        entry.signal = entry.signal.max(signal);
    }
    let mut list: Vec<_> = by_name.into_values().collect();
    list.sort_by(|a, b| b.connected.cmp(&a.connected).then(b.signal.cmp(&a.signal)).then(a.ssid.cmp(&b.ssid)));
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ein_eintrag_pro_netz_verbundenes_zuerst() {
        let raw = vec![
            ("Nachbar".into(), 2, true),
            ("Zuhause".into(), 1, true),
            ("Zuhause".into(), 3, true),
            ("".into(), 4, true),
            ("Café".into(), 4, false),
        ];
        let list = merge(raw, Some("Zuhause"));
        let names: Vec<_> = list.iter().map(|n| (n.ssid.as_str(), n.signal, n.connected)).collect();
        assert_eq!(names, [("Zuhause", 3, true), ("Café", 4, false), ("Nachbar", 2, false)]);
        assert!(!list[1].secured);
    }
}
