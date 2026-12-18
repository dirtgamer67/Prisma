//! WebView2 „Speicher sparen“: Eine Seite, die gerade niemand benutzt (versteckte Suche,
//! Startmenü, Musikvideo-Ebene, Dock ohne Maus darüber), darf Zwischenspeicher freigeben.
//! Windows/WebView2 entscheidet selbst, was frei wird; die Seite läuft normal weiter.

use std::collections::HashMap;
use std::sync::{LazyLock, Mutex};

use tauri::WebviewWindow;
use webview2_com::Microsoft::Web::WebView2::Win32::{
    ICoreWebView2_19, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW, COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL,
};
use webview2_core::Interface;

/// Zuletzt gesetzte Stufe pro Fenster – nur bei einer Änderung an WebView2 schicken.
static LEVELS: LazyLock<Mutex<HashMap<String, bool>>> = LazyLock::new(Default::default);

/// `low = true`: Speicher sparen; `false`: normal (Fenster wird benutzt).
pub fn set_saving(window: &WebviewWindow, low: bool) {
    let label = window.label().to_string();
    let changed = LEVELS.lock().map(|mut map| map.insert(label.clone(), low) != Some(low)).unwrap_or(true);
    if !changed {
        return;
    }
    let level = if low { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_LOW } else { COREWEBVIEW2_MEMORY_USAGE_TARGET_LEVEL_NORMAL };
    let result = window.with_webview(move |webview| {
        // SAFETY: COM-Aufrufe an der WebView2 dieses Fensters; with_webview läuft im Haupt-Thread.
        let outcome = unsafe {
            webview
                .controller()
                .CoreWebView2()
                .and_then(|core| core.cast::<ICoreWebView2_19>())
                .and_then(|core| core.SetMemoryUsageTargetLevel(level))
        };
        if let Err(err) = outcome {
            log::warn!("Speicher sparen ({label}): {err}");
        }
    });
    if let Err(err) = result {
        log::warn!("Speicher sparen: {err}");
    }
}
