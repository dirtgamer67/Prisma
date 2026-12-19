//! „Alle Apps“ von Windows (`shell:AppsFolder`) – dieselbe Liste wie im Windows-Startmenü:
//! normale Programme, Store-Apps (WhatsApp, Rechner, Xbox-Spiele) und Spiele aus Steam/Epic.
//! Gestartet und mit Icon versehen werden sie über `shell:AppsFolder\<App-ID>`.

use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::Mutex;
use std::time::{Duration, Instant};

use windows::core::{Interface, PCWSTR, PWSTR};
use windows::Win32::Foundation::SIZE;
use windows::Win32::Graphics::Gdi::{DeleteObject, HGDIOBJ};
use windows::Win32::System::Com::{CoTaskMemFree, IBindCtx};
use windows::Win32::UI::Shell::{
    BHID_EnumItems, FOLDERID_AppsFolder, IEnumShellItems, IShellItem, IShellItemImageFactory, SHCreateItemFromParsingName,
    SHGetKnownFolderItem, KF_FLAG_DEFAULT, SIGDN, SIGDN_NORMALDISPLAY, SIGDN_PARENTRELATIVEPARSING, SIIGBF_BIGGERSIZEOK,
    SIIGBF_ICONONLY,
};

use crate::win32::to_wide;

/// Vorsilbe der Pfade, die eine App aus dieser Liste meinen.
pub const PREFIX: &str = r"shell:AppsFolder\";

type Apps = Vec<(String, String)>;

/// Zuletzt gelesene Liste: Das Lesen dauert ~0,3 s – die Suche soll sofort Ergebnisse zeigen.
static CACHE: Mutex<Option<(Instant, Apps)>> = Mutex::new(None);
/// So alt darf die gemerkte Liste sein, bevor sie im Hintergrund neu gelesen wird.
const FRESH: Duration = Duration::from_secs(10);
static REFRESHING: AtomicBool = AtomicBool::new(false);

/// Gemerkte Liste (beim allerersten Mal frisch gelesen); ist sie älter als `FRESH`, wird sie im
/// Hintergrund für das nächste Öffnen neu gelesen – neu installierte Apps erscheinen so gleich danach.
pub fn cached() -> Apps {
    let known = CACHE.lock().ok().and_then(|cache| cache.clone());
    match known {
        Some((at, apps)) => {
            if at.elapsed() > FRESH {
                refresh_in_background();
            }
            apps
        }
        None => refresh().unwrap_or_else(|err| {
            log::error!("{err}");
            Vec::new()
        }),
    }
}

/// Beim Start von Prisma einmal vorlesen, damit schon die erste Suche schnell ist.
pub fn refresh_in_background() {
    if REFRESHING.swap(true, Ordering::AcqRel) {
        return; // läuft schon
    }
    let spawned = std::thread::Builder::new().name("apps-folder".into()).spawn(|| {
        if let Err(err) = refresh() {
            log::error!("{err}");
        }
        REFRESHING.store(false, Ordering::Release);
    });
    if let Err(err) = spawned {
        REFRESHING.store(false, Ordering::Release);
        log::error!("Alle Apps im Hintergrund lesen: {err}");
    }
}

fn refresh() -> Result<Apps, String> {
    let apps = list()?;
    if let Ok(mut cache) = CACHE.lock() {
        *cache = Some((Instant::now(), apps.clone()));
    }
    Ok(apps)
}

/// Alle Einträge: (Anzeigename, Pfad zum Starten).
pub fn list() -> Result<Apps, String> {
    crate::audio_volume::ensure_com();
    // SAFETY: COM ist angemeldet; Ergebnis ist ein eigenes COM-Objekt.
    let folder: IShellItem = unsafe { SHGetKnownFolderItem(&FOLDERID_AppsFolder, KF_FLAG_DEFAULT, None) }
        .map_err(|e| format!("Alle Apps: {e}"))?;
    // SAFETY: COM-Aufruf auf gültigem Objekt.
    let items: IEnumShellItems =
        unsafe { folder.BindToHandler(None::<&IBindCtx>, &BHID_EnumItems) }.map_err(|e| format!("Alle Apps auflisten: {e}"))?;
    let mut found = Vec::new();
    loop {
        let mut batch: [Option<IShellItem>; 32] = Default::default();
        let mut fetched = 0u32;
        // SAFETY: `batch` hat Platz für 32 Einträge, `fetched` sagt, wie viele gefüllt wurden.
        if unsafe { items.Next(&mut batch, Some(&mut fetched)) }.is_err() || fetched == 0 {
            break;
        }
        for item in batch.iter().take(fetched as usize).flatten() {
            if let (Some(name), Some(id)) = (display_name(item, SIGDN_NORMALDISPLAY), display_name(item, SIGDN_PARENTRELATIVEPARSING))
                && is_app_id(&id)
            {
                found.push((name, format!("{PREFIX}{id}")));
            }
        }
    }
    Ok(found)
}

/// Webseiten und Handbücher stehen auch in „Alle Apps“ – in der Suche sind das keine Apps.
/// Spiele von Steam (`steam://rungameid/…`) und Store-Apps (`Paket!App`) bleiben.
pub fn is_app_id(id: &str) -> bool {
    let lower = id.to_lowercase();
    let web = lower.starts_with("http://") || lower.starts_with("https://");
    let document = [".html", ".htm", ".chm", ".pdf", ".txt", ".url"].iter().any(|ext| lower.ends_with(ext));
    !web && !document
}

fn display_name(item: &IShellItem, kind: SIGDN) -> Option<String> {
    // SAFETY: Die Shell legt den Text an; wir kopieren ihn und geben ihn genau einmal frei.
    unsafe {
        let raw: PWSTR = item.GetDisplayName(kind).ok()?;
        let text = raw.to_string().ok();
        CoTaskMemFree(Some(raw.0 as *const _));
        text.filter(|t| !t.is_empty())
    }
}

/// Icon einer App aus dieser Liste als PNG-data-URL (Store-Apps haben keine .exe mit Icon).
pub fn icon_data_url(path: &str, size: i32) -> Result<String, String> {
    crate::audio_volume::ensure_com();
    let wide = to_wide(path);
    // SAFETY: nullterminierter Pfad; Ergebnis ist ein eigenes COM-Objekt.
    let item: IShellItem = unsafe { SHCreateItemFromParsingName(PCWSTR(wide.as_ptr()), None::<&IBindCtx>) }
        .map_err(|e| format!("App {path}: {e}"))?;
    let factory: IShellItemImageFactory = item.cast().map_err(|e| format!("Bild von {path}: {e}"))?;
    // SAFETY: COM-Aufruf; das Bitmap gehört danach uns und wird unten freigegeben.
    let bitmap = unsafe { factory.GetImage(SIZE { cx: size, cy: size }, SIIGBF_ICONONLY | SIIGBF_BIGGERSIZEOK) }
        .map_err(|e| format!("Icon von {path}: {e}"))?;
    let url = crate::icons::premultiplied_bitmap_data_url(bitmap);
    // SAFETY: eigenes GDI-Objekt, genau einmal freigegeben.
    let _ = unsafe { DeleteObject(HGDIOBJ(bitmap.0)) };
    url
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn webseiten_und_handbuecher_sind_keine_apps() {
        assert!(is_app_id("steam://rungameid/1030300"));
        assert!(is_app_id("Microsoft.WindowsCalculator_8wekyb3d8bbwe!App"));
        assert!(is_app_id(r"{1AC14E77-02E7-4E5D-B744-2EB1AE5198B7}\cmd.exe"));
        assert!(!is_app_id("https://nodejs.org/"));
        assert!(!is_app_id(r"C:\Python\Doc\html\index.html"));
    }

    /// Liest die echte Liste dieses Rechners – nur mit `--ignored` (hängt vom Rechner ab).
    #[test]
    #[ignore]
    fn liste_und_icon_vom_echten_rechner() {
        let start = std::time::Instant::now();
        let apps = list().unwrap();
        let took = start.elapsed();
        println!("{} Apps in {took:?}", apps.len());
        for (name, path) in apps.iter().take(400) {
            println!("{name} | {path}");
        }
        assert!(!apps.is_empty());
        let (_, path) = &apps[0];
        assert!(icon_data_url(path, 128).unwrap().starts_with("data:image/png;base64,"));
    }
}
