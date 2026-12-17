//! Verfolgt, welche Apps gerade Fenster offen haben – ohne Dauerschleife.
//!
//! Ein eigener Thread meldet sich per `SetWinEventHook` bei Windows an und
//! schläft in `GetMessageW`, bis Windows ein Ereignis schickt (Fenster
//! erscheint, verschwindet, Vordergrund wechselt). Viele Ereignisse kurz
//! hintereinander werden mit einem 40-ms-Timer zusammengefasst.

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::sync::atomic::{AtomicU32, Ordering};
use std::sync::{Arc, Mutex};

use serde::Serialize;
use tauri::{AppHandle, Emitter};
use windows::Win32::Foundation::{HWND, LPARAM, WPARAM};
use windows::Win32::System::Threading::GetCurrentThreadId;
use windows::Win32::UI::Accessibility::{SetWinEventHook, HWINEVENTHOOK};
use windows::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetForegroundWindow, GetMessageW, KillTimer, SetTimer, TranslateMessage,
    CHILDID_SELF, EVENT_OBJECT_CLOAKED, EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE,
    EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_SHOW, EVENT_OBJECT_UNCLOAKED, EVENT_SYSTEM_FOREGROUND, MSG, OBJID_WINDOW,
    WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS, WM_APP, WM_TIMER, PostThreadMessageW,
};

use crate::{app_info, fullscreen, paths, taskbar, win32, window_filter};

/// Name des Ereignisses, das die Oberfläche empfängt.
pub const EVENT_NAME: &str = "running-apps-changed";
const DEBOUNCE_MS: u32 = 40;

#[derive(Debug, Clone, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunningApp {
    pub path: String,
    pub name: String,
    /// Fenster-Handles, vorderstes zuerst.
    pub windows: Vec<isize>,
}

#[derive(Debug, Clone, Default, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct RunningState {
    pub apps: Vec<RunningApp>,
    /// Pfad der App im Vordergrund (für die Markierung im Dock).
    pub active_path: Option<String>,
    /// Letztes App-Fenster im Vordergrund – wichtig für "nochmal klicken minimiert".
    #[serde(skip)]
    pub last_foreground: Option<isize>,
}

pub type SharedRunning = Arc<Mutex<RunningState>>;

struct Tracker {
    app: AppHandle,
    shared: SharedRunning,
    own_pid: u32,
    timer: usize,
    last_foreground: Option<isize>,
    known: HashSet<isize>,
    pid_paths: HashMap<u32, Option<String>>,
    names: HashMap<String, String>,
}

thread_local! {
    static TRACKER: RefCell<Option<Tracker>> = const { RefCell::new(None) };
}

/// Startet den Tracker-Thread.
pub fn start(app: AppHandle, shared: SharedRunning) {
    let spawned = std::thread::Builder::new()
        .name("window-tracker".into())
        .spawn(move || run(app, shared));
    if let Err(err) = spawned {
        log::error!("Fenster-Tracker konnte nicht starten: {err}");
    }
}

/// Thread-ID des Trackers, damit andere Threads ihm Aufträge schicken können.
static TRACKER_THREAD: AtomicU32 = AtomicU32::new(0);
/// Auftrag: "Prüf den Spielmodus jetzt" (siehe `request_fullscreen_check`).
const MSG_CHECK_FULLSCREEN: u32 = WM_APP + 1;

/// Bittet den Tracker-Thread, den Spielmodus neu zu prüfen (aus jedem Thread aufrufbar).
pub fn request_fullscreen_check() {
    let thread = TRACKER_THREAD.load(Ordering::SeqCst);
    // SAFETY: legt nur eine Nachricht in die Warteschlange des Tracker-Threads.
    if thread != 0 && let Err(err) = unsafe { PostThreadMessageW(thread, MSG_CHECK_FULLSCREEN, WPARAM(0), LPARAM(0)) } {
        log::warn!("Spielmodus-Prüfung nicht angestoßen: {err}");
    }
}

fn run(app: AppHandle, shared: SharedRunning) {
    // SAFETY: liest nur die eigene Thread-ID.
    TRACKER_THREAD.store(unsafe { GetCurrentThreadId() }, Ordering::SeqCst);
    let own_pid = std::process::id();
    // SAFETY: liest nur das aktuelle Vordergrundfenster.
    let foreground = unsafe { GetForegroundWindow() };
    let last_foreground = window_filter::is_app_window(&win32::window_info(foreground), own_pid)
        .then(|| win32::to_raw(foreground));
    TRACKER.with(|cell| {
        *cell.borrow_mut() = Some(Tracker {
            app,
            shared,
            own_pid,
            timer: 0,
            last_foreground,
            known: HashSet::new(),
            pid_paths: HashMap::new(),
            names: HashMap::new(),
        })
    });

    let ranges = [
        (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
        (EVENT_OBJECT_DESTROY, EVENT_OBJECT_HIDE), // DESTROY, SHOW, HIDE
        (EVENT_OBJECT_NAMECHANGE, EVENT_OBJECT_NAMECHANGE),
        (EVENT_OBJECT_CLOAKED, EVENT_OBJECT_UNCLOAKED),
    ];
    for (min, max) in ranges {
        // SAFETY: Der Callback lebt so lange wie das Programm.
        let hook: HWINEVENTHOOK = unsafe {
            SetWinEventHook(min, max, None, Some(on_event), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS)
        };
        if hook.0.is_null() {
            log::error!("SetWinEventHook für Ereignisse {min:#x}–{max:#x} fehlgeschlagen");
        }
    }
    with_tracker(Tracker::refresh);
    log::info!("Fenster-Tracker läuft");

    // Nachrichtenschleife: GetMessageW schläft, bis etwas passiert → 0 % CPU im Leerlauf.
    let mut msg = MSG::default();
    loop {
        // SAFETY: Standard-Nachrichtenschleife dieses Threads.
        let result = unsafe { GetMessageW(&mut msg, None, 0, 0) };
        if result.0 == 0 {
            break;
        }
        if result.0 == -1 {
            log::error!("GetMessageW fehlgeschlagen, Fenster-Tracker beendet");
            break;
        }
        if msg.message == WM_TIMER && msg.hwnd.0.is_null() {
            with_tracker(Tracker::on_timer);
        } else if msg.message == MSG_CHECK_FULLSCREEN && msg.hwnd.0.is_null() {
            fullscreen::check_now(own_pid);
        } else {
            // SAFETY: Nachricht kommt direkt von GetMessageW.
            unsafe {
                let _ = TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
    }
}

fn with_tracker(action: impl FnOnce(&mut Tracker)) {
    TRACKER.with(|cell| match cell.try_borrow_mut() {
        Ok(mut guard) => {
            if let Some(tracker) = guard.as_mut() {
                action(tracker);
            }
        }
        Err(_) => log::warn!("Fenster-Tracker gerade beschäftigt, Ereignis übersprungen"),
    });
}

/// Wird von Windows bei jedem Fenster-Ereignis aufgerufen.
unsafe extern "system" fn on_event(
    _hook: HWINEVENTHOOK,
    event: u32,
    hwnd: HWND,
    id_object: i32,
    id_child: i32,
    _thread: u32,
    _time: u32,
) {
    // Nur Ereignisse, die ein ganzes Fenster betreffen (nicht Buttons o. Ä.).
    if hwnd.0.is_null() || id_object != OBJID_WINDOW.0 || id_child != CHILDID_SELF as i32 {
        return;
    }
    with_tracker(|tracker| tracker.on_event(event, hwnd));
}

impl Tracker {
    fn on_event(&mut self, event: u32, hwnd: HWND) {
        if event == EVENT_OBJECT_SHOW {
            taskbar::on_window_shown(hwnd); // Taskleiste wieder aufgetaucht?
        }
        let raw = win32::to_raw(hwnd);
        let relevant = match event {
            EVENT_SYSTEM_FOREGROUND => {
                let info = win32::window_info(hwnd);
                fullscreen::on_foreground(hwnd, self.own_pid); // Spielmodus an/aus?
                if window_filter::is_app_window(&info, self.own_pid) {
                    self.last_foreground = Some(raw);
                } else if info.pid != self.own_pid {
                    // Desktop, Taskleiste o. Ä. im Vordergrund → keine App aktiv.
                    self.last_foreground = None;
                }
                true
            }
            EVENT_OBJECT_DESTROY => self.known.contains(&raw),
            EVENT_OBJECT_NAMECHANGE => !self.known.contains(&raw) && win32::is_top_level(hwnd),
            _ => win32::is_top_level(hwnd),
        };
        if relevant && self.timer == 0 {
            // SAFETY: Thread-Timer ohne Fenster; WM_TIMER landet in unserer Schleife.
            self.timer = unsafe { SetTimer(None, 0, DEBOUNCE_MS, None) };
            if self.timer == 0 {
                log::error!("SetTimer fehlgeschlagen, aktualisiere sofort");
                self.refresh();
            }
        }
    }

    fn on_timer(&mut self) {
        if self.timer != 0 {
            // SAFETY: Timer-ID stammt von SetTimer.
            if let Err(err) = unsafe { KillTimer(None, self.timer) } {
                log::warn!("KillTimer fehlgeschlagen: {err}");
            }
            self.timer = 0;
        }
        self.refresh();
    }

    /// Liest alle Fenster neu ein und meldet Änderungen an die Oberfläche.
    fn refresh(&mut self) {
        let mut apps: Vec<RunningApp> = Vec::new();
        let mut index: HashMap<String, usize> = HashMap::new();
        let mut known = HashSet::new();
        let mut seen_pids = HashSet::new();

        for hwnd in win32::top_level_windows() {
            let info = win32::window_info(hwnd);
            if !window_filter::is_app_window(&info, self.own_pid) {
                continue;
            }
            let Some(path) = self.app_path(hwnd, info.pid, &mut seen_pids) else {
                continue;
            };
            let raw = win32::to_raw(hwnd);
            known.insert(raw);
            let key = paths::normalize(&path);
            if let Some(&i) = index.get(&key) {
                apps[i].windows.push(raw);
            } else {
                let name = self
                    .names
                    .entry(key.clone())
                    .or_insert_with(|| app_info::display_name(&path))
                    .clone();
                index.insert(key, apps.len());
                apps.push(RunningApp { path, name, windows: vec![raw] });
            }
        }
        self.pid_paths.retain(|pid, _| seen_pids.contains(pid));
        self.known = known;

        if self.last_foreground.is_some_and(|fg| !self.known.contains(&fg)) {
            self.last_foreground = None;
        }
        let active_path = self.last_foreground.and_then(|fg| {
            apps.iter().find(|a| a.windows.contains(&fg)).map(|a| a.path.clone())
        });
        let next = RunningState { apps, active_path, last_foreground: self.last_foreground };

        let changed = {
            let mut state = self.shared.lock().unwrap_or_else(|poisoned| {
                log::error!("Zustand war gesperrt (Absturz in anderem Thread), mache weiter");
                poisoned.into_inner()
            });
            let changed = state.apps != next.apps || state.active_path != next.active_path;
            *state = next.clone();
            changed
        };
        if changed && let Err(err) = self.app.emit(EVENT_NAME, &next) {
            log::error!("Ereignis an Oberfläche fehlgeschlagen: {err}");
        }
    }

    /// Pfad der .exe zu einem Fenster, mit Zwischenspeicher pro Prozess.
    fn app_path(&mut self, hwnd: HWND, pid: u32, seen: &mut HashSet<u32>) -> Option<String> {
        seen.insert(pid);
        let path = self
            .pid_paths
            .entry(pid)
            .or_insert_with(|| win32::process_path(pid))
            .clone()?;
        if !path.to_lowercase().ends_with("applicationframehost.exe") {
            return Some(path);
        }
        // Store-App: echten Prozess im Kindfenster suchen (nicht zwischenspeichern,
        // weil ein Rahmen-Prozess viele Apps enthält).
        match win32::uwp_app_pid(hwnd, pid).and_then(win32::process_path) {
            Some(real) => Some(real),
            None => Some(path),
        }
    }
}
