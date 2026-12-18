//! Lautstärke über Windows Core Audio: gesamt (Standard-Ausgabegerät) und pro App
//! (Ton-Sitzungen). Zusammenfassen/Sortieren steht getestet in audio_sessions.rs,
//! Benachrichtigungen (Lautstärketasten, Gerätewechsel) in audio_watch.rs.

use serde::Serialize;
use windows::core::Interface;
use windows::Win32::Media::Audio::Endpoints::IAudioEndpointVolume;
use windows::Win32::Media::Audio::{
    eConsole, eRender, AudioSessionStateExpired, IAudioSessionControl2, IAudioSessionManager2, IMMDevice,
    IMMDeviceEnumerator, ISimpleAudioVolume, MMDeviceEnumerator,
};
use windows::Win32::System::Com::{CoCreateInstance, CoInitializeEx, CLSCTX_ALL, COINIT_MULTITHREADED};

use crate::audio_sessions::{self, AppVolume, RawSession};
use crate::{app_info, win32};

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct MasterVolume {
    /// 0.0 bis 1.0
    pub volume: f32,
    pub muted: bool,
}

/// COM für diesen Thread anmelden. Mehrfach aufrufen schadet nicht; ist der Thread schon
/// anders angemeldet (STA), ist COM trotzdem benutzbar.
pub fn ensure_com() {
    // SAFETY: einfache Anmeldung, kein Zeiger.
    let _ = unsafe { CoInitializeEx(None, COINIT_MULTITHREADED) };
}

pub fn enumerator() -> Result<IMMDeviceEnumerator, String> {
    ensure_com();
    // SAFETY: Standard-COM-Erzeugung des Geräte-Verzeichnisses.
    unsafe { CoCreateInstance(&MMDeviceEnumerator, None, CLSCTX_ALL) }.map_err(|e| format!("Audiogeräte: {e}"))
}

fn default_device() -> Result<IMMDevice, String> {
    // SAFETY: COM-Aufruf auf einem gültigen Objekt.
    unsafe { enumerator()?.GetDefaultAudioEndpoint(eRender, eConsole) }.map_err(|e| format!("Kein Ausgabegerät: {e}"))
}

pub fn endpoint_volume() -> Result<IAudioEndpointVolume, String> {
    // SAFETY: COM-Aufruf auf einem gültigen Gerät.
    unsafe { default_device()?.Activate::<IAudioEndpointVolume>(CLSCTX_ALL, None) }.map_err(|e| format!("Lautstärke: {e}"))
}

pub fn master() -> Result<MasterVolume, String> {
    let endpoint = endpoint_volume()?;
    // SAFETY: COM-Aufrufe auf einem gültigen Objekt.
    unsafe {
        Ok(MasterVolume {
            volume: endpoint.GetMasterVolumeLevelScalar().map_err(|e| format!("Lautstärke lesen: {e}"))?,
            muted: endpoint.GetMute().map_err(|e| format!("Stumm lesen: {e}"))?.as_bool(),
        })
    }
}

pub fn set_master(volume: Option<f32>, muted: Option<bool>) -> Result<MasterVolume, String> {
    let endpoint = endpoint_volume()?;
    // SAFETY: COM-Aufrufe auf einem gültigen Objekt; kein Ereignis-Kontext (null).
    unsafe {
        if let Some(volume) = volume {
            endpoint
                .SetMasterVolumeLevelScalar(volume.clamp(0.0, 1.0), std::ptr::null())
                .map_err(|e| format!("Lautstärke setzen: {e}"))?;
        }
        if let Some(muted) = muted {
            endpoint.SetMute(muted, std::ptr::null()).map_err(|e| format!("Stumm setzen: {e}"))?;
        }
    }
    master()
}

/// Alle Ton-Sitzungen des Standard-Geräts mit ihrem Lautstärke-Regler.
fn sessions() -> Result<Vec<(RawSession, ISimpleAudioVolume)>, String> {
    // SAFETY: COM-Aufrufe auf gültigen Objekten; jede Sitzung einzeln, Fehler überspringen sie.
    unsafe {
        let manager = default_device()?
            .Activate::<IAudioSessionManager2>(CLSCTX_ALL, None)
            .map_err(|e| format!("Sitzungen: {e}"))?;
        let list = manager.GetSessionEnumerator().map_err(|e| format!("Sitzungen auflisten: {e}"))?;
        let count = list.GetCount().map_err(|e| format!("Sitzungen zählen: {e}"))?;
        let mut found = Vec::new();
        for index in 0..count {
            let Ok(control) = list.GetSession(index) else { continue };
            if control.GetState().map(|s| s == AudioSessionStateExpired).unwrap_or(true) {
                continue;
            }
            let (Ok(control2), Ok(simple)) = (control.cast::<IAudioSessionControl2>(), control.cast::<ISimpleAudioVolume>()) else {
                continue;
            };
            let pid = control2.GetProcessId().unwrap_or(0);
            if pid == std::process::id() {
                continue; // Prisma selbst (stummes Musikvideo) muss niemand regeln
            }
            let raw = RawSession {
                pid,
                path: if pid == 0 { None } else { win32::process_path(pid) },
                system: control2.IsSystemSoundsSession().0 == 0, // S_OK = Systemklänge
                volume: simple.GetMasterVolume().unwrap_or(1.0),
                muted: simple.GetMute().map(|m| m.as_bool()).unwrap_or(false),
            };
            found.push((raw, simple));
        }
        Ok(found)
    }
}

pub fn apps() -> Result<Vec<AppVolume>, String> {
    let raw: Vec<RawSession> = sessions()?.into_iter().map(|(raw, _)| raw).collect();
    Ok(audio_sessions::group(&raw, app_info::display_name))
}

/// Lautstärke/Stumm einer App (alle ihre Sitzungen) setzen.
pub fn set_app(id: &str, volume: Option<f32>, muted: Option<bool>) -> Result<Vec<AppVolume>, String> {
    let mut changed = 0;
    for (raw, simple) in sessions()? {
        if audio_sessions::session_key(&raw) != id {
            continue;
        }
        // SAFETY: COM-Aufrufe auf einem gültigen Regler.
        unsafe {
            if let Some(volume) = volume {
                simple.SetMasterVolume(volume.clamp(0.0, 1.0), std::ptr::null()).map_err(|e| format!("App-Lautstärke: {e}"))?;
            }
            if let Some(muted) = muted {
                simple.SetMute(muted, std::ptr::null()).map_err(|e| format!("App stumm: {e}"))?;
            }
        }
        changed += 1;
    }
    if changed == 0 {
        log::warn!("Lautstärke: keine Sitzung für {id} (App inzwischen beendet?)");
    }
    apps()
}
