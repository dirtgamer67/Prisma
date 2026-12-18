//! Gesamtlautstärke live: Windows ruft uns bei jeder Änderung an (Lautstärketasten,
//! andere Programme) und wenn das Standard-Ausgabegerät wechselt (Kopfhörer rein/raus).
//! Kein Polling – der Thread schläft, bis Windows sich meldet. Ereignis `master-volume`.

use std::sync::mpsc::{channel, Sender};

use tauri::{AppHandle, Emitter};
use windows::core::{implement, PCWSTR};
use windows::Win32::Foundation::PROPERTYKEY;
use windows::Win32::Media::Audio::Endpoints::{IAudioEndpointVolumeCallback, IAudioEndpointVolumeCallback_Impl};
use windows::Win32::Media::Audio::{
    eConsole, eRender, EDataFlow, ERole, IMMNotificationClient, IMMNotificationClient_Impl, AUDIO_VOLUME_NOTIFICATION_DATA,
    DEVICE_STATE,
};

use crate::audio_volume::{self, MasterVolume};

pub const MASTER_EVENT: &str = "master-volume";

#[implement(IAudioEndpointVolumeCallback)]
struct VolumeCallback {
    app: AppHandle,
}

impl IAudioEndpointVolumeCallback_Impl for VolumeCallback_Impl {
    fn OnNotify(&self, data: *mut AUDIO_VOLUME_NOTIFICATION_DATA) -> windows::core::Result<()> {
        // SAFETY: Windows übergibt einen gültigen Zeiger, solange der Aufruf läuft.
        let Some(data) = (unsafe { data.as_ref() }) else { return Ok(()) };
        emit(&self.app, MasterVolume { volume: data.fMasterVolume, muted: data.bMuted.as_bool() });
        Ok(())
    }
}

#[implement(IMMNotificationClient)]
struct DeviceCallback {
    changed: Sender<()>,
}

impl IMMNotificationClient_Impl for DeviceCallback_Impl {
    fn OnDefaultDeviceChanged(&self, flow: EDataFlow, role: ERole, _id: &PCWSTR) -> windows::core::Result<()> {
        if flow == eRender && role == eConsole {
            let _ = self.changed.send(()); // Thread schon beendet → nichts mehr zu tun
        }
        Ok(())
    }
    fn OnDeviceStateChanged(&self, _id: &PCWSTR, _state: DEVICE_STATE) -> windows::core::Result<()> {
        Ok(())
    }
    fn OnDeviceAdded(&self, _id: &PCWSTR) -> windows::core::Result<()> {
        Ok(())
    }
    fn OnDeviceRemoved(&self, _id: &PCWSTR) -> windows::core::Result<()> {
        Ok(())
    }
    fn OnPropertyValueChanged(&self, _id: &PCWSTR, _key: &PROPERTYKEY) -> windows::core::Result<()> {
        Ok(())
    }
}

fn emit(app: &AppHandle, master: MasterVolume) {
    if let Err(err) = app.emit(MASTER_EVENT, master) {
        log::warn!("Lautstärke-Ereignis nicht gesendet: {err}");
    }
}

pub fn start(app: AppHandle) {
    if let Err(err) = std::thread::Builder::new().name("audio-watch".into()).spawn(move || run(app)) {
        log::error!("Lautstärke-Beobachter nicht gestartet: {err}");
    }
}

fn run(app: AppHandle) {
    let enumerator = match audio_volume::enumerator() {
        Ok(enumerator) => enumerator,
        Err(err) => return log::error!("Lautstärke-Beobachter: {err}"),
    };
    let (changed, device_changes) = channel();
    let device_callback: IMMNotificationClient = DeviceCallback { changed }.into();
    // SAFETY: Objekt bleibt bis zum Ende des Threads am Leben (device_callback).
    if let Err(err) = unsafe { enumerator.RegisterEndpointNotificationCallback(&device_callback) } {
        log::warn!("Gerätewechsel nicht beobachtbar: {err}");
    }
    let volume_callback: IAudioEndpointVolumeCallback = VolumeCallback { app: app.clone() }.into();
    loop {
        // Am aktuellen Standard-Gerät anmelden und gleich den Stand melden.
        let endpoint = match audio_volume::endpoint_volume() {
            Ok(endpoint) => {
                // SAFETY: Rückruf-Objekt lebt so lange wie der Thread.
                if let Err(err) = unsafe { endpoint.RegisterControlChangeNotify(&volume_callback) } {
                    log::warn!("Lautstärke-Änderungen nicht beobachtbar: {err}");
                }
                Some(endpoint)
            }
            Err(err) => {
                log::warn!("{err}");
                None
            }
        };
        match audio_volume::master() {
            Ok(master) => emit(&app, master),
            Err(err) => log::warn!("{err}"),
        }
        // Schlafen bis zum nächsten Gerätewechsel.
        if device_changes.recv().is_err() {
            break;
        }
        log::info!("Standard-Ausgabegerät gewechselt – Lautstärke neu verbunden");
        if let Some(endpoint) = endpoint {
            // SAFETY: wie oben, gleiches Objekt wieder abmelden.
            let _ = unsafe { endpoint.UnregisterControlChangeNotify(&volume_callback) };
        }
    }
}
