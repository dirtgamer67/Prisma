//! Verknüpfungen (.lnk) selbst auslesen: Woher kommt ihr Icon? Die Shell löst das in
//! Hintergrund-Threads oft nicht auf (SHGetFileInfo braucht dort einen STA-Thread).

use windows::core::{Interface, PCWSTR};
use windows::Win32::System::Com::{CoCreateInstance, IPersistFile, CLSCTX_INPROC_SERVER, STGM_READ};
use windows::Win32::UI::Shell::{IShellLinkW, ShellLink};

use crate::win32::to_wide;

/// (Datei mit dem Icon, Index) – eingetragenes Icon oder sonst das Ziel der Verknüpfung.
pub fn icon_source(lnk: &str) -> Option<(String, i32)> {
    crate::audio_volume::ensure_com();
    let wide = to_wide(lnk);
    // SAFETY: Standard-COM-Objekt; Puffer sind groß genug und leben bis nach den Aufrufen.
    unsafe {
        let link: IShellLinkW = CoCreateInstance(&ShellLink, None, CLSCTX_INPROC_SERVER).ok()?;
        link.cast::<IPersistFile>().ok()?.Load(PCWSTR(wide.as_ptr()), STGM_READ).ok()?;
        let mut buffer = [0u16; 1024];
        let mut index = 0i32;
        if link.GetIconLocation(&mut buffer, &mut index).is_ok() {
            let icon = from_wide(&buffer);
            if !icon.is_empty() {
                return Some((expand_env(&icon, |name| std::env::var(name).ok()), index));
            }
        }
        let mut target = [0u16; 1024];
        link.GetPath(&mut target, std::ptr::null_mut(), 0).ok()?;
        let target = from_wide(&target);
        (!target.is_empty()).then(|| (expand_env(&target, |name| std::env::var(name).ok()), 0))
    }
}

fn from_wide(buffer: &[u16]) -> String {
    let end = buffer.iter().position(|&c| c == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
}

/// %Umgebungsvariablen% ersetzen (Icon-Pfade stehen oft als „%SystemRoot%\…“ drin).
/// Unbekannte Variablen bleiben stehen.
pub fn expand_env(text: &str, lookup: impl Fn(&str) -> Option<String>) -> String {
    let mut out = String::new();
    let mut rest = text;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) => {
                let name = &after[..end];
                match lookup(name) {
                    Some(value) if !name.is_empty() => out.push_str(&value),
                    _ => {
                        out.push('%');
                        out.push_str(name);
                        out.push('%');
                    }
                }
                rest = &after[end + 1..];
            }
            None => {
                out.push_str(&rest[start..]);
                rest = "";
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::expand_env;

    #[test]
    fn ersetzt_bekannte_variablen_und_laesst_den_rest() {
        let lookup = |name: &str| (name == "SystemRoot").then(|| "C:\\Windows".to_string());
        assert_eq!(expand_env("%SystemRoot%\\system32\\x.exe", lookup), "C:\\Windows\\system32\\x.exe");
        assert_eq!(expand_env("%Unbekannt%\\a", lookup), "%Unbekannt%\\a");
        assert_eq!(expand_env("100% sicher", lookup), "100% sicher");
        assert_eq!(expand_env("ohne", lookup), "ohne");
    }
}
