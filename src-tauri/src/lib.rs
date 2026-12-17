//! Prisma – Einstiegspunkt des Rust-Kerns. Hier werden die Module zusammengesteckt.

mod app_actions;
mod app_info;
mod commands;
mod dock_window;
mod icons;
mod logging;
mod paths;
mod settings;
mod state;
mod win32;
mod window_filter;
mod window_tracker;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use tauri::Manager;

use crate::state::AppState;
use crate::window_tracker::RunningState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    logging::install_panic_hook();
    let running = Arc::new(Mutex::new(RunningState::default()));

    let result = tauri::Builder::default()
        .plugin(logging::plugin())
        .invoke_handler(tauri::generate_handler![
            commands::get_dock_state,
            commands::get_icon,
            commands::activate_app,
            commands::quit_app,
            commands::pin_app,
            commands::unpin_app,
            commands::set_dock_layout,
        ])
        .setup(move |app| {
            log::info!("Prisma startet (Version {})", env!("CARGO_PKG_VERSION"));
            let settings = settings::load_or_create(&paths::settings_file());
            log::info!("{} angepinnte Apps geladen", settings.pinned.len());
            app.manage(AppState {
                settings: Mutex::new(settings),
                running: running.clone(),
                icons: Mutex::new(HashMap::new()),
            });
            dock_window::setup(app.handle()).inspect_err(|e| log::error!("Dock-Fenster: {e}"))?;
            window_tracker::start(app.handle().clone(), running.clone());
            Ok(())
        })
        .run(tauri::generate_context!());

    if let Err(err) = result {
        log::error!("Prisma beendet mit Fehler: {err}");
        eprintln!("Prisma beendet mit Fehler: {err}");
        std::process::exit(1);
    }
}
