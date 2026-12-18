//! Bluetooth-Geräte für das Kontrollzentrum: gekoppelte (mit Verbindungsstatus) und
//! Geräte in der Nähe, die sich koppeln lassen. Nur auf Klick des Nutzers.
//! Geräte mit PIN-Abfrage koppelt Windows nicht still – dafür gibt es den Link zu den Einstellungen.

use std::collections::HashSet;

use serde::Serialize;
use windows::core::HSTRING;
use windows::Devices::Bluetooth::{BluetoothConnectionStatus, BluetoothDevice, BluetoothLEDevice};
use windows::Devices::Enumeration::{DeviceInformation, DevicePairingResultStatus};

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BtDevice {
    pub id: String,
    pub name: String,
    pub paired: bool,
    pub connected: bool,
}

pub fn devices() -> Result<Vec<BtDevice>, String> {
    crate::audio_volume::ensure_com();
    let mut all = Vec::new();
    for paired in [true, false] {
        let classic = BluetoothDevice::GetDeviceSelectorFromPairingState(paired);
        let low_energy = BluetoothLEDevice::GetDeviceSelectorFromPairingState(paired);
        for (selector, le) in [(classic, false), (low_energy, true)] {
            let selector = selector.map_err(|e| format!("Bluetooth-Filter: {e}"))?;
            let found = DeviceInformation::FindAllAsyncAqsFilter(&selector)
                .and_then(|op| op.join())
                .map_err(|e| format!("Bluetooth-Suche: {e}"))?;
            for info in found {
                let id = info.Id().map(|s| s.to_string_lossy()).unwrap_or_default();
                let name = info.Name().map(|s| s.to_string_lossy()).unwrap_or_default();
                let connected = paired && is_connected(&id, le);
                all.push(BtDevice { id, name, paired, connected });
            }
        }
    }
    Ok(merge(all))
}

fn is_connected(id: &str, le: bool) -> bool {
    let id = HSTRING::from(id);
    if le {
        BluetoothLEDevice::FromIdAsync(&id)
            .and_then(|op| op.join())
            .and_then(|d| d.ConnectionStatus())
            .is_ok_and(|s| s == BluetoothConnectionStatus::Connected)
    } else {
        BluetoothDevice::FromIdAsync(&id)
            .and_then(|op| op.join())
            .and_then(|d| d.ConnectionStatus())
            .is_ok_and(|s| s == BluetoothConnectionStatus::Connected)
    }
}

/// Koppeln (einfaches Koppeln ohne PIN). Ok(false) = Windows wollte mehr (→ Einstellungen).
pub fn pair(id: &str) -> Result<bool, String> {
    crate::audio_volume::ensure_com();
    let info = DeviceInformation::CreateFromIdAsync(&HSTRING::from(id))
        .and_then(|op| op.join())
        .map_err(|e| format!("Bluetooth-Gerät: {e}"))?;
    let status = info
        .Pairing()
        .and_then(|p| p.PairAsync())
        .and_then(|op| op.join())
        .and_then(|r| r.Status())
        .map_err(|e| format!("Bluetooth koppeln: {e}"))?;
    log::info!("Bluetooth koppeln {}: {status:?}", info.Name().map(|n| n.to_string_lossy()).unwrap_or_default());
    Ok(status == DevicePairingResultStatus::Paired || status == DevicePairingResultStatus::AlreadyPaired)
}

/// Namenlose Geräte weg, gleicher Name nur einmal (klassisch + LE), gekoppelte zuerst,
/// verbundene ganz oben, sonst nach Name.
pub fn merge(devices: Vec<BtDevice>) -> Vec<BtDevice> {
    let mut list: Vec<_> = devices.into_iter().filter(|d| !d.name.trim().is_empty()).collect();
    list.sort_by(|a, b| b.connected.cmp(&a.connected).then(b.paired.cmp(&a.paired)).then(a.name.cmp(&b.name)));
    let mut seen = HashSet::new();
    list.retain(|d| seen.insert(d.name.to_lowercase()));
    list
}

#[cfg(test)]
mod tests {
    use super::*;

    fn device(name: &str, paired: bool, connected: bool) -> BtDevice {
        BtDevice { id: name.into(), name: name.into(), paired, connected }
    }

    #[test]
    fn verbundene_zuerst_doppelte_und_namenlose_weg() {
        let list = merge(vec![
            device("Maus", false, false),
            device("Kopfhörer", true, false),
            device("", false, false),
            device("Kopfhörer", false, false),
            device("Box", true, true),
        ]);
        let names: Vec<_> = list.iter().map(|d| (d.name.as_str(), d.paired)).collect();
        assert_eq!(names, [("Box", true), ("Kopfhörer", true), ("Maus", false)]);
    }
}
