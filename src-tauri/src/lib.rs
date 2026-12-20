//! Prisma – Einstiegspunkt des Rust-Kerns. Hier werden die Module zusammengesteckt.

mod app_actions;
mod app_info;
mod bridge;
mod appbar;
mod audio_capture;
mod audio_meter;
mod audio_sessions;
mod audio_volume;
mod audio_watch;
mod commands;
mod control_commands;
mod dock_glass;
mod dock_window;
mod docks;
mod fullscreen;
mod glass_theme;
mod hyperglass;
pub mod guard;
mod apps_folder;
mod jarvis;
mod jarvis_protocol;
mod video_search;
mod icons;
mod logging;
mod neck_glass;
mod bluetooth;
mod network;
mod outside_click;
mod panel_glass;
mod popup_window;
mod power;
mod shortcut;
mod start_commands;
mod webview_memory;
mod wifi;
mod search_commands;
mod search_index;
mod search_window;
mod lyrics;
mod lyrics_offset;
mod media;
mod monitors;
mod media_info;
mod media_merge;
mod menu_commands;
mod paths;
mod queue;
mod settings;
mod settings_window;
mod stay_visible;
mod state;
mod taskbar;
mod theme;
mod thumbnails;
mod tray_click;
mod tray_data;
mod tray_host;
mod tray_promotion;
mod wallpaper;
mod win32;
mod timer;
mod window_glass;
mod window_filter;
mod window_tracker;

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use tauri::{Manager, RunEvent};

use crate::state::AppState;
use crate::window_tracker::RunningState;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    logging::install_panic_hook();
    let running = Arc::new(Mutex::new(RunningState::default()));

    let result = tauri::Builder::default()
        // Nur eine Prisma-Instanz: ein zweiter Start beendet sich sofort wieder.
        .plugin(tauri_plugin_single_instance::init(|_app, _args, _cwd| {
            log::info!("Prisma läuft schon – zweiter Start ignoriert");
        }))
        .plugin(logging::plugin())
        .invoke_handler(tauri::generate_handler![
            commands::get_dock_state,
            window_glass::set_glass_shape,
            timer::get_timer,
            timer::timer_action,
            commands::get_icon,
            commands::activate_app,
            commands::quit_app,
            menu_commands::launch_new,
            theme::get_theme,
            settings_window::open_settings_window,
            settings_window::close_settings_window,
            settings_window::get_app_settings,
            settings_window::set_app_setting,
            theme::set_theme,
            menu_commands::show_in_folder,
            commands::pin_app,
            commands::unpin_app,
            commands::set_dock_layout,
            commands::open_start_menu,
            commands::describe_windows,
            commands::show_thumbnails,
            commands::focus_window,
            commands::close_window,
            commands::get_media,
            commands::media_control,
            commands::media_seek,
            commands::get_lyrics,
            commands::set_video_visible,
            commands::get_music_video_enabled,
            commands::set_music_video_enabled,
            commands::get_lyrics_visible,
            commands::set_lyrics_visible,
            commands::get_lyrics_offsets,
            commands::set_lyrics_offset,
            commands::get_queue,
            control_commands::get_master_volume,
            control_commands::set_master_volume,
            control_commands::get_app_volumes,
            control_commands::set_app_volume,
            control_commands::get_network_state,
            control_commands::set_radio,
            control_commands::open_settings,
            control_commands::watch_outside_clicks,
            control_commands::tray_icons,
            control_commands::tray_click,
            control_commands::wifi_scan,
            control_commands::wifi_connect,
            control_commands::wifi_disconnect,
            control_commands::bluetooth_devices,
            control_commands::bluetooth_pair,
            search_commands::search_entries,
            search_commands::toggle_search,
            start_commands::hide_popups,
            start_commands::toggle_start_menu,
            start_commands::power_action,
            search_commands::open_search_result,
            search_commands::search_web,
            jarvis::jarvis_status,
            jarvis::jarvis_action,
            video_search::search_music_videos,
        ])
        .setup(move |app| {
            log::info!("Prisma startet (Version {})", env!("CARGO_PKG_VERSION"));
            let settings = settings::load_or_create(&paths::settings_file());
            log::info!("{} angepinnte Apps geladen", settings.pinned.len());
            let replace_taskbar = settings.replace_taskbar;
            let reserve_space = settings.reserve_dock_space;
            let tray_icons = settings.tray_icons;
            let visualizer = settings.visualizer;
            let jarvis_enabled = settings.jarvis;
            app.manage(AppState {
                settings: Mutex::new(settings),
                running: running.clone(),
                icons: Mutex::new(HashMap::new()),
            });
            if replace_taskbar {
                // Erst das Sicherheitsnetz, dann die Taskleiste verstecken.
                guard::start();
            }
            // Echtes Glas vor den Docks starten: deren Glas-Fenster fragen beim Anlegen danach.
            let state = app.state::<AppState>();
            let (real_glass, theme) = {
                let s = crate::state::lock(&state.settings, "Einstellungen");
                (s.real_glass, s.theme.clone())
            };
            if real_glass {
                hyperglass::start(&theme);
            }
            jarvis::start(app.handle(), jarvis_enabled); // vor den Docks: Kugel im Dock, falls Jarvis installiert ist
            docks::setup(app.handle(), replace_taskbar, reserve_space).inspect_err(|e| log::error!("Dock-Fenster: {e}"))?;
            window_tracker::start(app.handle().clone(), running.clone());
            timer::start(app.handle().clone());
            // Tray-Icons nur, wenn wir die Taskleiste ersetzen (sonst zeigt Windows sie ja selbst).
            crate::audio_capture::set_dock_enabled(app.handle(), visualizer);
            if replace_taskbar && tray_icons {
                tray_host::start(app.handle().clone());
            }
            queue::init(app.handle().clone()); // vor der Brücke (startet mit media)
            media::start(app.handle().clone());
            audio_watch::start(app.handle().clone());
            network::start(app.handle().clone());
            // Immer anlegen (unsichtbar, kostet kaum etwas): der Knopf im Widget
            // schaltet das Video dann ohne Neustart ein und aus.
            // Ohne Video-Ebene läuft das Dock trotzdem – nur loggen.
            if let Err(err) = wallpaper::create(app.handle()) {
                log::error!("Musikvideo-Ebene: {err}");
            }
            apps_folder::refresh_in_background(); // „Alle Apps“ vorlesen: erste Suche ohne Wartezeit
            if let Err(err) = search_window::create(app.handle()) {
                log::error!("Schnellsuche: {err}");
            }
            if let Err(err) = popup_window::create(app.handle(), &start_commands::START) {
                log::error!("Startmenü: {err}");
            }
            Ok(())
        })
        .build(tauri::generate_context!())
        .map(|app| {
            app.run(|_app, event| {
                if let RunEvent::Exit = event {
                    log::info!("Prisma wird beendet");
                    if taskbar::is_replacing() && let Err(err) = taskbar::restore() {
                        log::error!("Taskleiste zurückholen: {err}");
                    }
                }
            })
        });

    if let Err(err) = result {
        log::error!("Prisma beendet mit Fehler: {err}");
        eprintln!("Prisma beendet mit Fehler: {err}");
        std::process::exit(1);
    }
}
