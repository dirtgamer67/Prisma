//! Hals zwischen Panel und Dock-Balken fürs echte Glas – dieselbe Rechnung wie
//! `src/lib/glassMerge.ts`: Panel, zwei Tropfen und Balken werden per „weichem Minimum“ zu einer
//! Form verschmolzen. So hat das Glas hinter dem Hals genau die Form, die die Oberfläche zeichnet,
//! und Panel, Hals und Balken wirken als ein Stück. Reine Rechnung (getestet).

use super::render::{self, PxRect};

/// Kreis (ein Tropfen), Fenster-Pixel.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Blob {
    pub x: f32,
    pub y: f32,
    pub r: f32,
}

/// Der Hals in Fenster-Pixeln des Panel-Glases.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Neck {
    /// Sichtbare Panel-Form (Rechteck, Eckenradius) – während des Morphs ändert sich der Radius.
    pub panel: Option<(PxRect, f32)>,
    pub bar: PxRect,
    pub bar_radius: f32,
    pub upper: Blob,
    pub lower: Blob,
    pub fillet: f32,
    pub bridge: f32,
}

/// Abstand + Richtung nach außen.
pub type Field = (f32, f32, f32);

/// Weiches Minimum (wie `smin` in glassMerge.ts) samt Richtung: die Richtungen werden mit
/// demselben Gewicht gemischt, mit dem die Abstände verschmelzen.
pub fn smin(a: Field, b: Field, k: f32) -> Field {
    if k <= 0.0 || !a.0.is_finite() || !b.0.is_finite() {
        return if a.0 <= b.0 { a } else { b };
    }
    let h = (0.5 + 0.5 * (b.0 - a.0) / k).clamp(0.0, 1.0);
    let d = b.0 + (a.0 - b.0) * h - k * h * (1.0 - h);
    let (nx, ny) = (b.1 + (a.1 - b.1) * h, b.2 + (a.2 - b.2) * h);
    let len = (nx * nx + ny * ny).sqrt();
    if len > 1e-5 { (d, nx / len, ny / len) } else { (d, a.1, a.2) }
}

fn blob(c: &Blob, x: f32, y: f32) -> Field {
    if c.r <= 0.0 {
        return (f32::INFINITY, 0.0, 1.0);
    }
    let (dx, dy) = (x - c.x, y - c.y);
    let len = (dx * dx + dy * dy).sqrt();
    if len > 1e-5 { (len - c.r, dx / len, dy / len) } else { (-c.r, 0.0, 1.0) }
}

/// Panel, Hals und Balken verschmelzen. `own`: Abstand zur eigenen Form des Glases – gilt als
/// Panel, solange `neck.panel` fehlt.
pub fn combine(own: Field, neck: &Neck, x: f32, y: f32) -> Field {
    let panel = match neck.panel {
        Some((rect, radius)) => render::distance(&[rect], radius, x, y),
        None => own,
    };
    let top = smin(panel, blob(&neck.upper, x, y), neck.fillet);
    let bar = render::distance(&[neck.bar], neck.bar_radius, x, y);
    let bottom = smin(bar, blob(&neck.lower, x, y), neck.fillet);
    smin(top, bottom, neck.bridge)
}

/// Rechteck, in dem der Hals die Form verändern kann (samt dem Stück Balken darunter).
pub fn bounds(neck: &Neck) -> PxRect {
    let reach = neck.upper.r.max(neck.lower.r) * 2.0 + neck.fillet + neck.bridge + 4.0;
    let cx = (neck.upper.x + neck.lower.x) / 2.0;
    let top = neck.upper.y - neck.upper.r - neck.fillet;
    let bottom = neck.bar.1 as f32 + (neck.lower.r * 2.0 + neck.fillet).min((neck.bar.3 - neck.bar.1) as f32);
    let (l, r) = ((cx - reach).max(neck.bar.0 as f32), (cx + reach).min(neck.bar.2 as f32));
    (l.floor() as i32, top.floor() as i32, r.ceil() as i32, bottom.ceil() as i32)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn neck(upper_y: f32, lower_y: f32, bridge: f32) -> Neck {
        Neck {
            panel: None,
            bar: (0, 100, 400, 164),
            bar_radius: 8.0,
            upper: Blob { x: 200.0, y: upper_y, r: 12.0 },
            lower: Blob { x: 200.0, y: lower_y, r: 14.0 },
            fillet: 12.0,
            bridge,
        }
    }

    /// Panel: Unterkante bei y = 60.
    fn panel(x: f32, y: f32) -> Field {
        render::distance(&[(100, 0, 300, 60)], 18.0, x, y)
    }

    #[test]
    fn weiches_minimum_wie_in_der_oberflaeche() {
        // gleiche Zahlen wie glassMerge.test.ts: smin(2, 2, 4) = 1, k = 0 → hartes Minimum
        assert!((smin((2.0, 1.0, 0.0), (2.0, 0.0, 1.0), 4.0).0 - 1.0).abs() < 1e-6);
        assert_eq!(smin((3.0, 1.0, 0.0), (5.0, 0.0, 1.0), 0.0).0, 3.0);
        assert_eq!(smin((9.0, 1.0, 0.0), (1.0, 0.0, 1.0), 4.0).0, 1.0);
    }

    #[test]
    fn verbundener_hals_fuellt_die_luecke() {
        // Tropfen reichen bis y = 78 bzw. 82 – mit bridge 10 verbunden: Mitte ist innen.
        let n = neck(66.0, 96.0, 10.0);
        assert!(combine(panel(200.0, 80.0), &n, 200.0, 80.0).0 < 0.0);
        // seitlich daneben bleibt Luft
        assert!(combine(panel(140.0, 80.0), &n, 140.0, 80.0).0 > 0.0);
    }

    #[test]
    fn getrennter_hals_laesst_luft() {
        let n = neck(50.0, 112.0, 6.0); // Tropfen stecken fast ganz in Panel und Balken
        assert!(combine(panel(200.0, 80.0), &n, 200.0, 80.0).0 > 0.0);
        // fern vom Hals ist es genau der Balken
        let far = combine(panel(20.0, 130.0), &n, 20.0, 130.0);
        assert!((far.0 - render::distance(&[(0, 100, 400, 164)], 8.0, 20.0, 130.0).0).abs() < 1e-4);
    }

    #[test]
    fn panel_aus_dem_hals_ersetzt_die_eigene_form() {
        // Balken-Glas: eigene Form = Balken, das Panel kommt aus dem Hals → gleiches Feld wie im Panel-Glas
        let n = Neck { panel: Some(((100, 0, 300, 60), 18.0)), ..neck(66.0, 96.0, 10.0) };
        let bar_own = render::distance(&[(0, 100, 400, 164)], 8.0, 200.0, 90.0);
        let a = combine(bar_own, &n, 200.0, 90.0);
        let b = combine(panel(200.0, 90.0), &neck(66.0, 96.0, 10.0), 200.0, 90.0);
        assert!((a.0 - b.0).abs() < 1e-4);
    }

    #[test]
    fn grenzen_umfassen_den_hals() {
        let (l, t, r, b) = bounds(&neck(66.0, 96.0, 10.0));
        assert!(l < 180 && r > 220 && t < 60 && b > 100 && b <= 164);
    }
}
