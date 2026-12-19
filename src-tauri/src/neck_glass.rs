//! Hals zwischen Panel und Balken fürs echte Glas: die Oberfläche (`neckScene.ts`) schickt die
//! Form in CSS-Pixeln mit `set_dock_layout`; hier wird sie in Fenster-Pixel umgerechnet – einmal
//! fürs Panel-Glas (Koordinaten des Dock-Fensters) und einmal fürs Balken-Glas (dessen Fenster
//! liegt genau auf dem Balken). Beide zeichnen so dieselbe verschmolzene Form und treffen sich
//! nahtlos an der Oberkante des Balkens. Reine Rechnung (getestet).

use serde::Deserialize;

use crate::hyperglass::merge::{Blob, Neck};
use crate::panel_glass::PxRect;

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
pub struct SceneBox {
    pub x: f64,
    pub y: f64,
    pub width: f64,
    pub height: f64,
    pub radius: f64,
}

#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
pub struct SceneBlob {
    pub x: f64,
    pub y: f64,
    pub r: f64,
}

/// Wie `MergeScene` in glassMerge.ts.
#[derive(Debug, Clone, Copy, Deserialize, PartialEq)]
pub struct NeckScene {
    pub panel: SceneBox,
    pub bar: SceneBox,
    pub upper: SceneBlob,
    pub lower: SceneBlob,
    pub fillet: f64,
    pub bridge: f64,
}

/// In Fenster-Pixel umrechnen; `offset` = Lage des Ziel-Fensters im Dock-Fenster (Pixel).
pub fn to_px(scene: &NeckScene, scale: f64, offset: (i32, i32)) -> Neck {
    let (ox, oy) = (f64::from(offset.0), f64::from(offset.1));
    let x = |v: f64| (v * scale - ox) as f32;
    let y = |v: f64| (v * scale - oy) as f32;
    let len = |v: f64| (v * scale) as f32;
    let px = |v: f64, o: f64| (v * scale - o).round() as i32;
    let b = &scene.bar;
    let p = &scene.panel;
    Neck {
        panel: Some(((px(p.x, ox), px(p.y, oy), px(p.x + p.width, ox), px(p.y + p.height, oy)), len(p.radius))),
        bar: (px(b.x, ox), px(b.y, oy), px(b.x + b.width, ox), px(b.y + b.height, oy)),
        bar_radius: len(b.radius),
        upper: Blob { x: x(scene.upper.x), y: y(scene.upper.y), r: len(scene.upper.r) },
        lower: Blob { x: x(scene.lower.x), y: y(scene.lower.y), r: len(scene.lower.r) },
        fillet: len(scene.fillet),
        bridge: len(scene.bridge),
    }
}

/// Zusätzliche Fläche fürs Panel-Glas: Bereich des Halses, aber nur bis zur Oberkante des
/// Balkens – den Balken selbst zeichnet sein eigenes Glas (doppelt übereinander sähe man).
pub fn panel_area(neck: &Neck) -> Option<PxRect> {
    let (l, t, r, b) = crate::hyperglass::merge::bounds(neck);
    let bottom = b.min(neck.bar.1);
    (r > l && bottom > t).then_some((l, t, r, bottom))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn scene() -> NeckScene {
        NeckScene {
            panel: SceneBox { x: 200.0, y: 40.0, width: 200.0, height: 150.0, radius: 18.0 },
            bar: SceneBox { x: 100.0, y: 200.0, width: 400.0, height: 64.0, radius: 8.0 },
            upper: SceneBlob { x: 300.0, y: 180.0, r: 12.0 },
            lower: SceneBlob { x: 300.0, y: 214.0, r: 14.0 },
            fillet: 12.0,
            bridge: 10.0,
        }
    }

    #[test]
    fn rechnet_mit_skalierung_und_versatz() {
        let n = to_px(&scene(), 1.5, (150, 300));
        assert_eq!(n.bar, (0, 0, 600, 96)); // Balken-Glas: Balken = ganzes Fenster
        assert_eq!(n.panel, Some(((150, -240, 450, -15), 27.0)));
        assert_eq!(n.upper, Blob { x: 300.0, y: -30.0, r: 18.0 });
        assert_eq!((n.fillet, n.bridge, n.bar_radius), (18.0, 15.0, 12.0));
    }

    #[test]
    fn panel_flaeche_endet_am_balken() {
        let n = to_px(&scene(), 1.0, (0, 0));
        let (l, t, r, b) = panel_area(&n).expect("Fläche");
        assert_eq!(b, 200);
        assert!(l < 288 && r > 312 && t < 168);
        // kein Hals mehr über dem Balken → keine Fläche
        let flat = Neck { upper: Blob { y: 400.0, ..n.upper }, ..n };
        assert_eq!(panel_area(&flat), None);
    }
}
