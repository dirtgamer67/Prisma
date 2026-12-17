//! Entscheidet, ob ein Fenster ein "echtes" App-Fenster ist, das ins Dock gehört.
//! Reine Logik ohne Windows-Aufrufe – deshalb gut testbar.

const WS_EX_TOOLWINDOW: u32 = 0x0000_0080;
const WS_EX_APPWINDOW: u32 = 0x0004_0000;
const WS_EX_NOACTIVATE: u32 = 0x0800_0000;

/// Fensterklassen der Windows-Oberfläche selbst (Taskleiste, Desktop).
const SHELL_CLASSES: &[&str] = &["Shell_TrayWnd", "Shell_SecondaryTrayWnd", "Progman", "WorkerW"];

#[derive(Debug, Clone, Default)]
pub struct WindowInfo {
    pub visible: bool,
    /// "Verhüllt": z. B. Fenster auf anderen virtuellen Desktops oder versteckte Store-Apps.
    pub cloaked: bool,
    /// Hat ein Besitzer-Fenster (typisch für Dialoge).
    pub has_owner: bool,
    pub ex_style: u32,
    pub title_len: i32,
    pub class_name: String,
    pub pid: u32,
}

/// Gleiche Regeln wie Alt+Tab: sichtbar, mit Titel, kein Werkzeugfenster, kein Dialog.
pub fn is_app_window(window: &WindowInfo, own_pid: u32) -> bool {
    if !window.visible || window.cloaked || window.title_len <= 0 || window.pid == own_pid {
        return false;
    }
    if SHELL_CLASSES.contains(&window.class_name.as_str()) {
        return false;
    }
    let forced_app = window.ex_style & WS_EX_APPWINDOW != 0;
    if !forced_app && window.ex_style & (WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE) != 0 {
        return false;
    }
    !window.has_owner || forced_app
}

#[cfg(test)]
mod tests {
    use super::*;

    fn normal() -> WindowInfo {
        WindowInfo {
            visible: true,
            title_len: 5,
            class_name: "Chrome_WidgetWin_1".into(),
            pid: 42,
            ..WindowInfo::default()
        }
    }

    #[test]
    fn normal_window_counts() {
        assert!(is_app_window(&normal(), 1));
    }

    #[test]
    fn hidden_cloaked_untitled_and_own_windows_are_skipped() {
        assert!(!is_app_window(&WindowInfo { visible: false, ..normal() }, 1));
        assert!(!is_app_window(&WindowInfo { cloaked: true, ..normal() }, 1));
        assert!(!is_app_window(&WindowInfo { title_len: 0, ..normal() }, 1));
        assert!(!is_app_window(&normal(), 42), "eigenes Fenster");
    }

    #[test]
    fn tool_windows_and_dialogs_are_skipped_unless_appwindow() {
        assert!(!is_app_window(&WindowInfo { ex_style: WS_EX_TOOLWINDOW, ..normal() }, 1));
        assert!(!is_app_window(&WindowInfo { has_owner: true, ..normal() }, 1));
        let forced = WindowInfo { has_owner: true, ex_style: WS_EX_APPWINDOW, ..normal() };
        assert!(is_app_window(&forced, 1));
    }

    #[test]
    fn taskbar_is_skipped() {
        let taskbar = WindowInfo { class_name: "Shell_TrayWnd".into(), ..normal() };
        assert!(!is_app_window(&taskbar, 1));
    }
}
