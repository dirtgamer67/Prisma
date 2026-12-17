//! Gemeinsamer Zustand, auf den alle Befehle zugreifen.

use std::collections::HashMap;
use std::sync::{Mutex, MutexGuard};

use crate::settings::Settings;
use crate::window_tracker::SharedRunning;

pub struct AppState {
    pub settings: Mutex<Settings>,
    pub running: SharedRunning,
    /// Icon-Zwischenspeicher: normalisierter Pfad → data-URL.
    pub icons: Mutex<HashMap<String, String>>,
}

/// Sperrt einen Mutex. Ist er "vergiftet" (ein anderer Thread ist abgestürzt),
/// wird das geloggt und trotzdem weitergemacht, statt das Dock abstürzen zu lassen.
pub fn lock<'a, T>(mutex: &'a Mutex<T>, what: &str) -> MutexGuard<'a, T> {
    mutex.lock().unwrap_or_else(|poisoned| {
        log::error!("{what}: Sperre war vergiftet, mache weiter");
        poisoned.into_inner()
    })
}
