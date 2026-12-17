//! Prisma – Einstiegspunkt des Rust-Kerns. Hier werden die Module zusammengesteckt.

mod logging;
mod paths;
mod settings;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    logging::install_panic_hook();
    tauri::Builder::default()
        .plugin(logging::plugin())
        .setup(|_app| {
            log::info!("Prisma startet (Version {})", env!("CARGO_PKG_VERSION"));
            let settings = settings::load_or_create(&paths::settings_file());
            log::info!("{} angepinnte Apps geladen", settings.pinned.len());
            Ok(())
        })
        .run(tauri::generate_context!())
        .expect("Tauri konnte nicht gestartet werden");
}
