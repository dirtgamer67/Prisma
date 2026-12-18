//! Welche Tray-Icons hat der Nutzer in Windows angeheftet (immer sichtbar)?
//! Windows 11 merkt sich das pro Programm unter HKCU\Control Panel\NotifyIconSettings
//! (`ExecutablePath`, `IsPromoted`). Wir LESEN das nur – geändert wird dort nichts.
//! Pfade beginnen oft mit einer Ordner-GUID, z. B. „{6D809377-…}\Discord\Discord.exe“.

use windows::core::{GUID, PCWSTR, PWSTR};
use windows::Win32::Foundation::ERROR_SUCCESS;
use windows::Win32::System::Com::CoTaskMemFree;
use windows::Win32::System::Registry::{
    RegCloseKey, RegEnumKeyExW, RegGetValueW, RegOpenKeyExW, HKEY, HKEY_CURRENT_USER, KEY_READ, RRF_RT_REG_DWORD,
    RRF_RT_REG_SZ,
};
use windows::Win32::UI::Shell::{SHGetKnownFolderPath, KF_FLAG_DEFAULT};

use crate::win32::to_wide;

const KEY: &str = r"Control Panel\NotifyIconSettings";

/// Ein Eintrag aus der Registry: (Pfad der .exe, wie gespeichert; angeheftet?).
pub type Entry = (String, bool);

/// „{GUID}\Rest“ → „C:\Ordner\Rest“; Pfade ohne GUID bleiben, wie sie sind.
pub fn expand_folder(path: &str, folder: impl Fn(&str) -> Option<String>) -> String {
    if let Some(rest) = path.strip_prefix('{')
        && let Some(end) = rest.find('}')
        && let Some(base) = folder(&rest[..end])
    {
        return format!("{}{}", base.trim_end_matches('\\'), &rest[end + 1..]);
    }
    path.to_string()
}

/// Angeheftet, wenn irgendein Eintrag mit diesem Pfad angeheftet ist.
/// Unbekannte Programme gelten als nicht angeheftet (wie bei Windows: neue Icons landen im Überlauf).
pub fn is_promoted(entries: &[(String, bool)], exe: &str) -> bool {
    entries.iter().any(|(path, promoted)| *promoted && crate::paths::same_path(path, exe))
}

/// Alle Einträge lesen und die Ordner-GUIDs auflösen.
pub fn read() -> Vec<Entry> {
    let mut entries = Vec::new();
    let key_name = to_wide(KEY);
    let mut key = HKEY::default();
    // SAFETY: nur lesend öffnen; der Schlüssel wird unten geschlossen.
    if unsafe { RegOpenKeyExW(HKEY_CURRENT_USER, PCWSTR(key_name.as_ptr()), None, KEY_READ, &mut key) } != ERROR_SUCCESS {
        return entries; // gibt es erst ab Windows 11 – kein Fehler
    }
    for index in 0..2000 {
        let mut name = [0u16; 128];
        let mut len = name.len() as u32;
        // SAFETY: Puffer und Länge passen zusammen.
        let status = unsafe { RegEnumKeyExW(key, index, Some(PWSTR(name.as_mut_ptr())), &mut len, None, None, None, None) };
        if status != ERROR_SUCCESS {
            break;
        }
        let sub: Vec<u16> = name[..len as usize].iter().copied().chain([0]).collect();
        if let Some(path) = read_string(key, &sub, "ExecutablePath") {
            let promoted = read_dword(key, &sub, "IsPromoted") == Some(1);
            entries.push((expand_folder(&path, known_folder), promoted));
        }
    }
    // SAFETY: von RegOpenKeyExW geöffnet.
    let _ = unsafe { RegCloseKey(key) };
    entries
}

fn read_string(key: HKEY, sub: &[u16], value: &str) -> Option<String> {
    let value = to_wide(value);
    let mut buffer = [0u16; 1024];
    let mut size = (buffer.len() * 2) as u32;
    // SAFETY: Puffergröße in Bytes wird mitgegeben.
    let status = unsafe {
        RegGetValueW(key, PCWSTR(sub.as_ptr()), PCWSTR(value.as_ptr()), RRF_RT_REG_SZ, None, Some(buffer.as_mut_ptr().cast()), Some(&mut size))
    };
    if status != ERROR_SUCCESS {
        return None;
    }
    let chars = (size as usize / 2).min(buffer.len());
    let end = buffer[..chars].iter().position(|&c| c == 0).unwrap_or(chars);
    Some(String::from_utf16_lossy(&buffer[..end]))
}

fn read_dword(key: HKEY, sub: &[u16], value: &str) -> Option<u32> {
    let value = to_wide(value);
    let mut data = 0u32;
    let mut size = 4u32;
    // SAFETY: Ziel ist ein u32, Größe 4 Bytes.
    let status = unsafe {
        RegGetValueW(key, PCWSTR(sub.as_ptr()), PCWSTR(value.as_ptr()), RRF_RT_REG_DWORD, None, Some((&mut data as *mut u32).cast()), Some(&mut size))
    };
    (status == ERROR_SUCCESS).then_some(data)
}

fn known_folder(guid: &str) -> Option<String> {
    let id = GUID::try_from(guid).ok()?;
    // SAFETY: Windows legt den Text an, wir geben ihn mit CoTaskMemFree frei.
    unsafe {
        let path = SHGetKnownFolderPath(&id, KF_FLAG_DEFAULT, None).ok()?;
        let text = path.to_string().ok();
        CoTaskMemFree(Some(path.0 as *const _));
        text
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn loest_ordner_guid_auf() {
        let folder = |id: &str| (id == "6D809377-6AF0-444B-8957-A3773F02200E").then(|| r"C:\Program Files\".to_string());
        assert_eq!(expand_folder(r"{6D809377-6AF0-444B-8957-A3773F02200E}\Steam\steam.exe", folder), r"C:\Program Files\Steam\steam.exe");
        assert_eq!(expand_folder(r"C:\Spiele\app.exe", folder), r"C:\Spiele\app.exe");
        assert_eq!(expand_folder(r"{UNBEKANNT}\x.exe", folder), r"{UNBEKANNT}\x.exe");
    }

    #[test]
    fn angeheftet_nur_wenn_ein_eintrag_es_sagt() {
        let entries = vec![(r"C:\A\discord.exe".to_string(), true), (r"C:\B\steam.exe".to_string(), false)];
        assert!(is_promoted(&entries, r"c:\a\Discord.exe"));
        assert!(!is_promoted(&entries, r"C:\B\steam.exe"));
        assert!(!is_promoted(&entries, r"C:\C\neu.exe"));
    }
}
