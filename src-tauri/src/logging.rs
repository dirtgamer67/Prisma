//! Log-Datei in `%APPDATA%\prisma\logs\prisma.log`.
//!
//! Überall im Code schreiben wir mit `log::info!`, `log::warn!` und
//! `log::error!`. Dieses Modul sorgt dafür, dass das in einer Datei landet.

use log::LevelFilter;
use tauri_plugin_log::{RotationStrategy, Target, TargetKind, TimezoneStrategy};

use crate::paths;

/// Größe, ab der eine neue Log-Datei begonnen wird (2 MB).
const MAX_LOG_SIZE: u128 = 2 * 1024 * 1024;
/// So viele alte Log-Dateien behalten wir.
const KEEP_OLD_LOGS: usize = 5;

/// Baut das Tauri-Log-Plugin.
pub fn plugin() -> tauri::plugin::TauriPlugin<tauri::Wry> {
    let mut builder = tauri_plugin_log::Builder::new()
        .clear_targets()
        .target(Target::new(TargetKind::Folder {
            path: paths::logs_dir(),
            file_name: Some("prisma".into()),
        }))
        .level(LevelFilter::Info)
        .max_file_size(MAX_LOG_SIZE)
        .rotation_strategy(RotationStrategy::KeepSome(KEEP_OLD_LOGS))
        .timezone_strategy(TimezoneStrategy::UseLocal);

    // Beim Entwickeln zusätzlich im Terminal anzeigen.
    if cfg!(debug_assertions) {
        builder = builder
            .target(Target::new(TargetKind::Stdout))
            .level(LevelFilter::Debug);
    }
    builder.build()
}

/// Schreibt Abstürze (panics) ins Log, bevor das Programm endet.
pub fn install_panic_hook() {
    let default_hook = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        log::error!("Absturz: {info}");
        default_hook(info);
    }));
}
