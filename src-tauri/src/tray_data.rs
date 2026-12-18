//! Tray-Icons verwalten: Programme melden ihre Icons per WM_COPYDATA an das Fenster
//! `Shell_TrayWnd` (Format SHELLTRAYDATA mit NOTIFYICONDATA – Handles darin immer 32 Bit).
//! Hier nur reine Logik: Nachricht lesen und die Icon-Liste nachführen (getestet).

use serde::Serialize;

pub const SIGNATURE: u32 = 0x3475_3423;
pub const NIM_ADD: u32 = 0;
pub const NIM_MODIFY: u32 = 1;
pub const NIM_DELETE: u32 = 2;
pub const NIM_SETVERSION: u32 = 4;
pub const NIF_MESSAGE: u32 = 0x1;
pub const NIF_ICON: u32 = 0x2;
pub const NIF_TIP: u32 = 0x4;
pub const NIF_STATE: u32 = 0x8;
pub const NIF_GUID: u32 = 0x20;
pub const NIS_HIDDEN: u32 = 0x1;

/// NOTIFYICONDATAW, wie die Shell es verschickt (Handles als 32-Bit-Werte).
#[repr(C)]
#[derive(Clone, Copy)]
pub struct NotifyIconData {
    pub cb_size: u32,
    pub hwnd: u32,
    pub uid: u32,
    pub flags: u32,
    pub callback_message: u32,
    pub hicon: u32,
    pub tip: [u16; 128],
    pub state: u32,
    pub state_mask: u32,
    pub info: [u16; 256],
    pub version: u32,
    pub info_title: [u16; 64],
    pub info_flags: u32,
    pub guid: [u8; 16],
    pub balloon_icon: u32,
}

#[repr(C)]
#[derive(Clone, Copy)]
pub struct TrayMessage {
    pub signature: u32,
    pub message: u32,
    pub data: NotifyIconData,
}

impl Default for NotifyIconData {
    fn default() -> Self {
        // SAFETY-frei: alles Zahlen/Felder, Null ist ein gültiger Wert.
        Self {
            cb_size: 0,
            hwnd: 0,
            uid: 0,
            flags: 0,
            callback_message: 0,
            hicon: 0,
            tip: [0; 128],
            state: 0,
            state_mask: 0,
            info: [0; 256],
            version: 0,
            info_title: [0; 64],
            info_flags: 0,
            guid: [0; 16],
            balloon_icon: 0,
        }
    }
}

/// Nachricht aus den WM_COPYDATA-Bytes lesen; zu kurze Daten werden mit Nullen aufgefüllt.
pub fn parse(bytes: &[u8]) -> Option<TrayMessage> {
    if bytes.len() < 8 {
        return None;
    }
    let mut message = TrayMessage { signature: 0, message: 0, data: NotifyIconData::default() };
    let size = std::mem::size_of::<TrayMessage>().min(bytes.len());
    // SAFETY: Ziel ist ein POD-Struct ohne Zeiger, wir kopieren höchstens seine Größe.
    unsafe { std::ptr::copy_nonoverlapping(bytes.as_ptr(), (&mut message as *mut TrayMessage).cast::<u8>(), size) };
    (message.signature == SIGNATURE).then_some(message)
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum IconKey {
    Guid([u8; 16]),
    Owner { hwnd: u32, uid: u32 },
}

impl IconKey {
    fn of(data: &NotifyIconData) -> Self {
        if data.flags & NIF_GUID != 0 && data.guid != [0; 16] {
            Self::Guid(data.guid)
        } else {
            Self::Owner { hwnd: data.hwnd, uid: data.uid }
        }
    }

    pub fn id(&self) -> String {
        match self {
            Self::Guid(g) => g.iter().map(|b| format!("{b:02x}")).collect(),
            Self::Owner { hwnd, uid } => format!("{hwnd:x}-{uid}"),
        }
    }
}

#[derive(Debug, Clone, PartialEq)]
pub struct TrayIcon {
    pub key: IconKey,
    pub hwnd: u32,
    pub uid: u32,
    pub callback_message: u32,
    pub version: u32,
    pub tip: String,
    pub hidden: bool,
    /// PNG als data-URL (umgewandelt, solange das Icon-Handle noch gültig war).
    pub icon: Option<String>,
}

/// Was die Oberfläche bekommt.
#[derive(Debug, Clone, PartialEq, Serialize)]
pub struct TrayItem {
    pub id: String,
    pub tip: String,
    pub icon: String,
    /// In Windows angeheftet → direkt im Dock, sonst im Überlauf „^“.
    pub promoted: bool,
}

fn text(chars: &[u16]) -> String {
    let end = chars.iter().position(|&c| c == 0).unwrap_or(chars.len());
    String::from_utf16_lossy(&chars[..end])
}

/// Nachricht auf die Liste anwenden. `icon` = schon umgewandeltes Icon, falls NIF_ICON gesetzt.
/// Rückgabe: true = Nachricht angenommen (für die Antwort an das Programm).
pub fn apply(icons: &mut Vec<TrayIcon>, message: u32, data: &NotifyIconData, icon: Option<String>) -> bool {
    let key = IconKey::of(data);
    let index = icons.iter().position(|i| i.key == key);
    match (message, index) {
        // Schon da (z. B. nach dem Rundruf erneut angemeldet): einfach aktualisieren.
        (NIM_ADD, Some(i)) => {
            update(&mut icons[i], data, icon);
            true
        }
        (NIM_ADD, None) => {
            let mut entry = TrayIcon { key, hwnd: data.hwnd, uid: data.uid, callback_message: 0, version: 0, tip: String::new(), hidden: false, icon: None };
            update(&mut entry, data, icon);
            icons.push(entry);
            true
        }
        (NIM_MODIFY, Some(i)) => {
            update(&mut icons[i], data, icon);
            true
        }
        (NIM_DELETE, Some(i)) => {
            icons.remove(i);
            true
        }
        (NIM_SETVERSION, Some(i)) => {
            icons[i].version = data.version;
            true
        }
        _ => false,
    }
}

fn update(entry: &mut TrayIcon, data: &NotifyIconData, icon: Option<String>) {
    if data.flags & NIF_MESSAGE != 0 {
        entry.callback_message = data.callback_message;
    }
    if data.flags & NIF_ICON != 0 && icon.is_some() {
        entry.icon = icon;
    }
    if data.flags & NIF_TIP != 0 {
        entry.tip = text(&data.tip);
    }
    if data.flags & NIF_STATE != 0 && data.state_mask & NIS_HIDDEN != 0 {
        entry.hidden = data.state & NIS_HIDDEN != 0;
    }
}

/// Sichtbare Icons mit Bild, in der Reihenfolge des Hinzufügens.
pub fn visible(icons: &[TrayIcon], promoted: impl Fn(&TrayIcon) -> bool) -> Vec<TrayItem> {
    icons
        .iter()
        .filter(|i| !i.hidden)
        .filter_map(|i| Some(TrayItem { id: i.key.id(), tip: i.tip.clone(), icon: i.icon.clone()?, promoted: promoted(i) }))
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn data(hwnd: u32, uid: u32, flags: u32, tip: &str) -> NotifyIconData {
        let mut d = NotifyIconData { hwnd, uid, flags, callback_message: 0x8001, ..Default::default() };
        for (slot, ch) in d.tip.iter_mut().zip(tip.encode_utf16()) {
            *slot = ch;
        }
        d
    }

    #[test]
    fn liest_nachricht_und_prueft_die_signatur() {
        let message = TrayMessage { signature: SIGNATURE, message: NIM_ADD, data: data(1, 2, NIF_TIP, "Hallo") };
        // SAFETY (Test): POD-Struct als Bytes ansehen.
        let bytes = unsafe { std::slice::from_raw_parts((&message as *const TrayMessage).cast::<u8>(), std::mem::size_of::<TrayMessage>()) };
        let parsed = parse(bytes).expect("gültig");
        assert_eq!((parsed.message, parsed.data.uid, text(&parsed.data.tip)), (NIM_ADD, 2, "Hallo".to_string()));
        let mut wrong = bytes.to_vec();
        wrong[0] = 0;
        assert!(parse(&wrong).is_none());
        assert!(parse(&bytes[..4]).is_none());
    }

    #[test]
    fn hinzufuegen_aendern_verstecken_loeschen() {
        let mut icons = Vec::new();
        assert!(apply(&mut icons, NIM_ADD, &data(1, 7, NIF_TIP | NIF_ICON | NIF_MESSAGE, "Discord"), Some("png1".into())));
        assert_eq!(visible(&icons, |_| true), [TrayItem { id: "1-7".into(), tip: "Discord".into(), icon: "png1".into(), promoted: true }]);
        // Erneut anmelden = aktualisieren, kein zweiter Eintrag.
        assert!(apply(&mut icons, NIM_ADD, &data(1, 7, NIF_TIP, "Discord"), None));
        assert_eq!(icons.len(), 1);

        // Nur der Tooltip ändert sich – das Icon bleibt.
        assert!(apply(&mut icons, NIM_MODIFY, &data(1, 7, NIF_TIP, "Discord – 3 neue"), None));
        assert_eq!(visible(&icons, |_| false)[0].tip, "Discord – 3 neue");
        assert_eq!(visible(&icons, |_| false)[0].icon, "png1");

        let mut hide = data(1, 7, NIF_STATE, "");
        hide.state = NIS_HIDDEN;
        hide.state_mask = NIS_HIDDEN;
        assert!(apply(&mut icons, NIM_MODIFY, &hide, None));
        assert!(visible(&icons, |_| false).is_empty());

        assert!(apply(&mut icons, NIM_DELETE, &data(1, 7, 0, ""), None));
        assert!(icons.is_empty());
        assert!(!apply(&mut icons, NIM_MODIFY, &data(1, 7, NIF_TIP, "weg"), None));
    }

    #[test]
    fn guid_ist_der_schluessel_wenn_gesetzt() {
        let mut icons = Vec::new();
        let mut with_guid = data(1, 1, NIF_GUID | NIF_TIP, "A");
        with_guid.guid = [9; 16];
        apply(&mut icons, NIM_ADD, &with_guid, Some("x".into()));
        let mut same_guid_other_window = data(2, 5, NIF_GUID | NIF_TIP, "B");
        same_guid_other_window.guid = [9; 16];
        assert!(apply(&mut icons, NIM_MODIFY, &same_guid_other_window, None));
        assert_eq!(icons[0].tip, "B");
        let mut version = data(1, 1, NIF_GUID, "");
        version.guid = [9; 16];
        version.version = 4;
        assert!(apply(&mut icons, NIM_SETVERSION, &version, None));
        assert_eq!(icons[0].version, 4);
    }
}
