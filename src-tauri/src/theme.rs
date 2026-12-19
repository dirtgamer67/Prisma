//! Theme: Optik des Docks (Unschärfe, Tönung, Glanz, Ecken).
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

impl Corners {
    /// Eckenradius des Dock-Balkens in logischen Pixeln (gleich wie `--bar-radius` in theme.ts).
    pub fn bar_radius(self) -> f64 {
        match self {
            Corners::Round => 8.0,
            Corners::Small => 4.0,
            Corners::Square => 0.0,
        }
    }

    /// Eckenradius der schwebenden Panels in logischen Pixeln (gleich wie `--panel-radius` in theme.ts).
    pub fn panel_radius(self) -> f64 {
        match self {
            Corners::Round => 18.0,
            Corners::Small => 10.0,
            Corners::Square => 0.0,
        }
    }
}

/// Apples zwei Glas-Varianten: „Normal“ deckt mehr (gut lesbar), „Klar“ lässt mehr durch.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub enum GlassVariant {
    Regular,
    Clear,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct Theme {
    /// Tönung des Glases als „#rrggbb“.
    pub tint: String,
    /// Tönung an? Aus = Balken und Panels fast farblos, nur noch das Glas (CSS in theme.ts).
    pub tinted: bool,
    /// Wie stark die Tönung deckt (0 = keine Farbe, 1 = ganz deckend). Macht das CSS des Balkens.
    pub strength: f32,
    /// Unschärfe des Glases (0 = aus, scharfer Hintergrund; 1 = volles Acrylic).
    pub blur: f32,
    /// Glanz oben am Balken und Helligkeit des Randes (0..1).
    pub sheen: f32,
    pub corners: Corners,
    /// Liquid-Glass-Effekte: Lichtfleck unter der Maus, Glas-Dicke, Icons federn beim Klick.
    pub light: bool,
    /// Echtes Glas hinter den Panels über dem Dock (Kontrollzentrum, Mini-Player, Menüs, Vorschau).
    pub panels: bool,
    /// Glas für die Fenster: Suche, Startmenü, Einstellungen.
    pub windows: bool,
    /// Glas-Karten im Musik-Modus (Warteschlange).
    pub scene: bool,
    pub variant: GlassVariant,
    /// Barrierefreiheit: alle Flächen fast deckend, keine Unschärfe.
    pub reduce_transparency: bool,
    /// Panels, Startmenü und Suche gehen als Glas-Blase auf (sonst nur Einblenden).
    pub bubbles: bool,
}

impl Default for Theme {
    fn default() -> Self {
        // Entspricht der Optik vor den Themes.
        Self {
            tint: "#181820".into(),
            tinted: true,
            strength: 0.35,
            blur: 1.0,
            sheen: 0.5,
            corners: Corners::Round,
            light: true,
            panels: true,
            windows: true,
            scene: true,
            variant: GlassVariant::Regular,
            reduce_transparency: false,
            bubbles: true,
        }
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
        self.blur = clamp01(self.blur);
        self
    }

    /// Farbe für das Acrylic: fast ohne Deckkraft – die Tönung liegt im CSS darüber
    /// (so bleibt sie, auch wenn die Unschärfe ausgeblendet wird).
    pub fn acrylic_rgba(&self) -> (u8, u8, u8, u8) {
        let (r, g, b) = parse_hex(&self.tint).unwrap_or((24, 24, 32));
        (r, g, b, 1)
    }

    /// Echtes Glas (Acrylic) hinter den Panels über dem Dock?
    pub fn panel_glass(&self) -> bool {
        self.panels && !self.reduce_transparency && self.blur_alpha().is_some()
    }

    /// Echtes Glas (Acrylic) für Suche, Startmenü und Einstellungen?
    pub fn window_glass(&self) -> bool {
        self.windows && !self.reduce_transparency && self.blur_alpha().is_some()
    }

    /// Durchsichtigkeit des Glas-Fensters (0..255), `None` = Acrylic ganz aus.
    pub fn blur_alpha(&self) -> Option<u8> {
        let blur = clamp01(self.blur);
        (blur > 0.004).then(|| (blur * 255.0).round() as u8)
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
    crate::glass_theme::apply(&app, &theme);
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
        let broken =
            Theme { tint: "rot".into(), strength: 7.0, blur: -1.0, sheen: f32::NAN, corners: Corners::Small, ..Theme::default() }.sanitize();
        assert_eq!(broken.blur, 0.0);
        assert_eq!(broken.tint, Theme::default().tint);
        assert_eq!(broken.strength, 1.0);
        assert_eq!(broken.sheen, 0.5);
        assert_eq!(broken.corners, Corners::Small);
        assert_eq!(Theme { tint: "#ABCDEF".into(), ..Theme::default() }.sanitize().tint, "#abcdef");
    }

    #[test]
    fn unschaerfe_null_schaltet_acrylic_ab() {
        assert_eq!(Theme { blur: 0.0, ..Theme::default() }.blur_alpha(), None);
        assert_eq!(Theme { blur: 0.5, ..Theme::default() }.blur_alpha(), Some(128));
        assert_eq!(Theme::default().blur_alpha(), Some(255));
        assert_eq!(Theme::default().acrylic_rgba(), (24, 24, 32, 1));
    }

    #[test]
    fn fehlende_felder_nehmen_standardwerte() {
        let theme: Theme = serde_json::from_str(r##"{"tint":"#102030"}"##).expect("gültig");
        assert_eq!((theme.tint.as_str(), theme.corners, theme.light), ("#102030", Corners::Round, true));
        assert!(theme.panels && theme.windows && theme.scene && !theme.reduce_transparency);
        assert_eq!(theme.variant, GlassVariant::Regular);
    }

    #[test]
    fn glas_nur_mit_unschaerfe_und_ohne_reduzierte_transparenz() {
        assert!(Theme::default().panel_glass() && Theme::default().window_glass());
        assert!(!Theme { blur: 0.0, ..Theme::default() }.panel_glass());
        assert!(!Theme { reduce_transparency: true, ..Theme::default() }.window_glass());
        assert!(!Theme { panels: false, ..Theme::default() }.panel_glass());
        assert!(Theme { panels: false, ..Theme::default() }.window_glass());
        assert_eq!(Corners::Small.panel_radius(), 10.0);
    }
}
