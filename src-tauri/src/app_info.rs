//! Anzeigename einer App aus den Datei-Infos der .exe ("Microsoft Edge" statt "msedge").

use std::ffi::c_void;
use std::path::Path;

use windows::Win32::Storage::FileSystem::{GetFileVersionInfoSizeW, GetFileVersionInfoW, VerQueryValueW};
use windows::core::PCWSTR;

use crate::win32::to_wide;

pub fn display_name(exe_path: &str) -> String {
    file_description(exe_path)
        .filter(|name| !name.is_empty())
        .unwrap_or_else(|| fallback_name(exe_path))
}

/// "C:\...\notepad.exe" → "Notepad"
pub fn fallback_name(exe_path: &str) -> String {
    let stem = Path::new(exe_path)
        .file_stem()
        .map(|s| s.to_string_lossy().into_owned())
        .unwrap_or_else(|| exe_path.to_string());
    let mut chars = stem.chars();
    match chars.next() {
        Some(first) => first.to_uppercase().chain(chars).collect(),
        None => stem,
    }
}

fn file_description(exe_path: &str) -> Option<String> {
    let wide = to_wide(exe_path);
    // SAFETY: Puffergröße kommt von Windows, alle Zeiger zeigen in `data`.
    unsafe {
        let size = GetFileVersionInfoSizeW(PCWSTR(wide.as_ptr()), None);
        if size == 0 {
            return None;
        }
        let mut data = vec![0u8; size as usize];
        GetFileVersionInfoW(PCWSTR(wide.as_ptr()), None, size, data.as_mut_ptr() as *mut c_void).ok()?;

        // Erst die Sprache der Datei herausfinden, dann den Text in dieser Sprache lesen.
        let (lang, codepage) = {
            let (ptr, len) = query(&data, r"\VarFileInfo\Translation")?;
            if len < 4 {
                return None;
            }
            let pair = ptr as *const u16;
            (*pair, *pair.add(1))
        };
        let key = format!(r"\StringFileInfo\{lang:04x}{codepage:04x}\FileDescription");
        let (ptr, len) = query(&data, &key)?;
        let text = std::slice::from_raw_parts(ptr as *const u16, len as usize);
        Some(String::from_utf16_lossy(text).trim_end_matches('\0').trim().to_string())
    }
}

/// SAFETY: `data` muss ein gültiger Versions-Block sein.
unsafe fn query(data: &[u8], key: &str) -> Option<(*mut c_void, u32)> {
    let key = to_wide(key);
    let mut ptr: *mut c_void = std::ptr::null_mut();
    let mut len = 0u32;
    // SAFETY: siehe Funktionskommentar.
    let ok = unsafe { VerQueryValueW(data.as_ptr() as *const c_void, PCWSTR(key.as_ptr()), &mut ptr, &mut len) };
    (ok.as_bool() && !ptr.is_null()).then_some((ptr, len))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fallback_capitalizes_file_stem() {
        assert_eq!(fallback_name(r"C:\Windows\notepad.exe"), "Notepad");
    }

    #[test]
    fn explorer_has_a_description() {
        let name = display_name(r"C:\Windows\explorer.exe");
        assert!(!name.is_empty());
        assert_ne!(name, "Explorer.exe");
    }
}
