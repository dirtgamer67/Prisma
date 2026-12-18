//! Theme: Optik des Docks (Tönung und Stärke des Acrylic-Glases, Glanz, Ecken).
//! Steht in settings.json unter `theme`; Werte werden immer geprüft (`sanitize`), damit eine
//! von Hand kaputt geschriebene Datei das Dock nicht unsichtbar oder unlesbar macht.

use serde::{Deserialize, Serialize};
use tauri::{AppHandle, Emitter, State};

use crate::state::AppState;

pub const THEME_EVENT: &str = "theme-changed";

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum Corners {
    Round,
    Small,
    Square,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Theme {
    /// Tönung des Glases als „#rrggbb“.
    pub tint: String,
    /// Wie stark die Tönung deckt (0 = klares Glas, 1 = fast undurchsichtig).
    pub strength: f32,
    /// Glanz oben am Balken und Helligkeit des Randes (0..1).
    pub sheen: f32,
    pub corners: Corners,
}

impl Default for Theme {
    fn default() -> Self {
        // Entspricht der Optik vor den Themes.
        Self { tint: "#181820".into(), strength: 0.35, sheen: 0.5, corners: Corners::Round }
    }
}

impl Theme {
    /// Werte in gültige Bereiche bringen; kaputte Farbe → Standardfarbe.
    pub fn sanitize(mut self) -> Self {
        if parse_hex(&self.tint).is_none() {
            self.tint = Theme::default().tint;
        }
        self.tint = self.tint.to_lowercase();
        self.strength = clamp01(self.strength);
        self.sheen = clamp01(self.sheen);
        self
    }

    /// Farbe + Deckkraft für das Acrylic des Glas-Fensters.
    pub fn acrylic_rgba(&self) -> (u8, u8, u8, u8) {
        let (r, g, b) = parse_hex(&self.tint).unwrap_or((24, 24, 32));
        // 10..230: ganz 0 sähe aus wie gar kein Glas, 255 deckt das Acrylic komplett zu.
        (r, g, b, (10.0 + clamp01(self.strength) * 220.0).round() as u8)
    }
}

fn clamp01(value: f32) -> f32 {
    if value.is_nan() { 0.5 } else { value.clamp(0.0, 1.0) }
}

/// „#rrggbb“ → (r, g, b)
pub fn parse_hex(text: &str) -> Option<(u8, u8, u8)> {
    let hex = text.strip_prefix('#')?;
    if hex.len() != 6 || !hex.chars().all(|c| c.is_ascii_hexdigit()) {
        return None;
    }
    let part = |i: usize| u8::from_str_radix(&hex[i..i + 2], 16).ok();
    Some((part(0)?, part(2)?, part(4)?))
}

#[tauri::command]
pub fn get_theme(state: State<'_, AppState>) -> Theme {
    crate::state::lock(&state.settings, "Einstellungen").theme.clone()
}

#[tauri::command]
pub fn set_theme(app: AppHandle, theme: Theme, state: State<'_, AppState>) -> Result<Theme, String> {
    let theme = theme.sanitize();
    {
        let mut settings = crate::state::lock(&state.settings, "Einstellungen");
        settings.theme = theme.clone();
        crate::settings::save(&crate::paths::settings_file(), &settings).inspect_err(|e| log::error!("{e}"))?;
    }
    crate::dock_window::apply_theme(&app, &theme);
    app.emit(THEME_EVENT, &theme).map_err(|e| format!("Theme-Ereignis: {e}"))?;
    Ok(theme)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn liest_hex_farben() {
        assert_eq!(parse_hex("#ff8000"), Some((255, 128, 0)));
        assert_eq!(parse_hex("ff8000"), None);
        assert_eq!(parse_hex("#ff80"), None);
        assert_eq!(parse_hex("#gg0000"), None);
    }

    #[test]
    fn bringt_kaputte_werte_in_ordnung() {
        let broken = Theme { tint: "rot".into(), strength: 7.0, sheen: f32::NAN, corners: Corners::Small }.sanitize();
        assert_eq!(broken.tint, Theme::default().tint);
        assert_eq!(broken.strength, 1.0);
        assert_eq!(broken.sheen, 0.5);
        assert_eq!(broken.corners, Corners::Small);
        assert_eq!(Theme { tint: "#ABCDEF".into(), ..Theme::default() }.sanitize().tint, "#abcdef");
    }

    #[test]
    fn deckkraft_bleibt_im_sichtbaren_bereich() {
        let clear = Theme { strength: 0.0, ..Theme::default() };
        let solid = Theme { strength: 1.0, ..Theme::default() };
        assert_eq!(clear.acrylic_rgba().3, 10);
        assert_eq!(solid.acrylic_rgba().3, 230);
        assert_eq!(Theme::default().acrylic_rgba(), (24, 24, 32, 87));
    }

    #[test]
    fn fehlende_felder_nehmen_standardwerte() {
        let theme: Theme = serde_json::from_str(r##"{"tint":"#102030"}"##).expect("gültig");
        assert_eq!((theme.tint.as_str(), theme.corners), ("#102030", Corners::Round));
    }
}
