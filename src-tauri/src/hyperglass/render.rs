//! Echtes Glas, reine Rechnung (getestet): Aus einem verkleinerten Bildschirmbild hinter Prismas
//! Glas-Fenstern wird weichgezeichnetes Glas mit Lichtbrechung am Rand – wie eine dicke
//! Glaslinse, die am Rand den Hintergrund von weiter draußen hereinholt (mit leichten
//! Farbsäumen) – plus feiner Lichtkante.

/// Rechteck in Fenster-Pixeln: links, oben, rechts, unten.
pub type PxRect = (i32, i32, i32, i32);

/// Verkleinertes Bildschirmbild (RGB 0..255), `scale` Bildschirm-Pixel pro Bild-Pixel.
pub struct Backdrop {
    pub width: usize,
    pub height: usize,
    /// Bildschirm-Position des Pixels (0, 0).
    pub left: f32,
    pub top: f32,
    pub scale: f32,
    pub pixels: Vec<[f32; 3]>,
}

/// Wie das Glas aussieht.
#[derive(Clone, Copy, Debug)]
pub struct Look {
    /// Breite der brechenden Randzone in Bildschirm-Pixeln.
    pub band: f32,
    /// Wie weit der Rand den Hintergrund heranholt (Anteil von `band`).
    pub strength: f32,
    /// Sättigung (1 = unverändert).
    pub saturation: f32,
    /// Farbsaum am Rand: Rot wird um diesen Anteil weiter geholt, Blau um ihn weniger.
    pub chroma: f32,
}

/// Ein Glas-Fenster: Lage auf dem Bildschirm, Größe, Form.
pub struct Target<'a> {
    pub origin: (i32, i32),
    pub width: usize,
    pub height: usize,
    pub rects: &'a [PxRect],
    pub radius: f32,
    /// Hals zum Dock-Balken (nur beim Panel-Glas während der Blasen-Animation).
    pub neck: Option<&'a super::merge::Neck>,
}

impl Backdrop {
    /// Box-Weichzeichner (zweimal = fast Gauß), `radius` in Bild-Pixeln.
    pub fn blur(&mut self, radius: usize) {
        if radius == 0 || self.width == 0 || self.height == 0 {
            return;
        }
        for _ in 0..2 {
            box_pass(&mut self.pixels, self.width, self.height, radius, true);
            box_pass(&mut self.pixels, self.width, self.height, radius, false);
        }
    }

    /// Farbe an einer Bildschirm-Position (bilinear, am Rand festgehalten).
    fn sample(&self, sx: f32, sy: f32) -> [f32; 3] {
        let x = ((sx - self.left) / self.scale - 0.5).clamp(0.0, (self.width - 1) as f32);
        let y = ((sy - self.top) / self.scale - 0.5).clamp(0.0, (self.height - 1) as f32);
        let (x0, y0) = (x as usize, y as usize);
        let (x1, y1) = ((x0 + 1).min(self.width - 1), (y0 + 1).min(self.height - 1));
        let (fx, fy) = (x - x0 as f32, y - y0 as f32);
        let at = |xx: usize, yy: usize| self.pixels[yy * self.width + xx];
        let (a, b, c, d) = (at(x0, y0), at(x1, y0), at(x0, y1), at(x1, y1));
        let mut out = [0.0; 3];
        for i in 0..3 {
            let top = a[i] + (b[i] - a[i]) * fx;
            let bottom = c[i] + (d[i] - c[i]) * fx;
            out[i] = top + (bottom - top) * fy;
        }
        out
    }
}

fn box_pass(pixels: &mut [[f32; 3]], width: usize, height: usize, radius: usize, horizontal: bool) {
    let (lines, len) = if horizontal { (height, width) } else { (width, height) };
    let index = |line: usize, i: usize| if horizontal { line * width + i } else { i * width + line };
    let mut row = vec![[0.0f32; 3]; len];
    let norm = 1.0 / (2 * radius + 1) as f32;
    for line in 0..lines {
        for (i, slot) in row.iter_mut().enumerate() {
            *slot = pixels[index(line, i)];
        }
        let at = |i: isize| row[i.clamp(0, len as isize - 1) as usize];
        let mut sum = [0.0f32; 3];
        for i in -(radius as isize)..=(radius as isize) {
            let p = at(i);
            (0..3).for_each(|c| sum[c] += p[c]);
        }
        for i in 0..len {
            pixels[index(line, i)] = sum.map(|v| v * norm);
            let (add, sub) = (at(i as isize + radius as isize + 1), at(i as isize - radius as isize));
            (0..3).for_each(|c| sum[c] += add[c] - sub[c]);
        }
    }
}

/// Abstand zum Rand der Form (negativ = innen) und Richtung nach außen.
pub fn distance(rects: &[PxRect], radius: f32, x: f32, y: f32) -> (f32, f32, f32) {
    let mut best = (f32::MAX, 0.0, 1.0);
    for &(l, t, r, b) in rects {
        let (hw, hh) = ((r - l) as f32 / 2.0, (b - t) as f32 / 2.0);
        let rr = radius.min(hw).min(hh).max(0.0);
        let (px, py) = (x - (l as f32 + hw), y - (t as f32 + hh));
        let (qx, qy) = (px.abs() - (hw - rr), py.abs() - (hh - rr));
        let (ox, oy) = (qx.max(0.0), qy.max(0.0));
        let outside = (ox * ox + oy * oy).sqrt();
        let d = outside + qx.max(qy).min(0.0) - rr;
        let (nx, ny) = if outside > 1e-4 {
            (ox / outside, oy / outside)
        } else if qx > qy {
            (1.0, 0.0)
        } else {
            (0.0, 1.0)
        };
        if d < best.0 {
            best = (d, nx * px.signum(), ny * py.signum());
        }
    }
    best
}

/// Kleinstes Rechteck um alle Formen, im Fenster festgehalten.
pub fn bounds(rects: &[PxRect], width: usize, height: usize) -> Option<(usize, usize, usize, usize)> {
    let (mut l, mut t, mut r, mut b) = (i32::MAX, i32::MAX, i32::MIN, i32::MIN);
    for &(x0, y0, x1, y1) in rects.iter().filter(|(x0, y0, x1, y1)| x1 > x0 && y1 > y0) {
        (l, t, r, b) = (l.min(x0), t.min(y0), r.max(x1), b.max(y1));
    }
    let clamp = |v: i32, max: usize| v.clamp(0, max as i32) as usize;
    let area = (clamp(l, width), clamp(t, height), clamp(r, width), clamp(b, height));
    (l != i32::MAX && area.2 > area.0 && area.3 > area.1).then_some(area)
}

/// Glas in `area` (Fenster-Pixel) zeichnen: BGRA, vormultipliert, Zeile für Zeile (`width * 4`).
/// Außerhalb der Form wird es durchsichtig.
pub fn paint(back: &Backdrop, target: &Target, look: &Look, out: &mut [u8], area: (usize, usize, usize, usize)) {
    let (ox, oy) = (target.origin.0 as f32, target.origin.1 as f32);
    let band = look.band.max(1.0);
    // Der Hals ändert die Form nur in seiner Nähe – außerhalb genügt der einfache Abstand.
    let neck = target.neck.map(|n| (n, super::merge::bounds(n)));
    for y in area.1..area.3.min(target.height) {
        for x in area.0..area.2.min(target.width) {
            let i = (y * target.width + x) * 4;
            let Some(px) = out.get_mut(i..i + 4) else { return };
            let (fx, fy) = (x as f32 + 0.5, y as f32 + 0.5);
            let mut field = distance(target.rects, target.radius, fx, fy);
            if let Some((neck, (l, t, r, b))) = neck
                && (l..r).contains(&(x as i32))
                && (t..b).contains(&(y as i32))
            {
                field = super::merge::combine(field, neck, fx, fy);
            }
            let (d, nx, ny) = field;
            let alpha = (0.5 - d).clamp(0.0, 1.0);
            if alpha <= 0.0 {
                px.copy_from_slice(&[0, 0, 0, 0]);
                continue;
            }
            let depth = -d;
            // Rand: Hintergrund von weiter draußen holen, Rot etwas weiter als Blau (Farbsaum).
            let edge = (1.0 - depth / band).clamp(0.0, 1.0);
            let pull = band * look.strength * edge * edge;
            let (sx, sy) = (ox + fx, oy + fy);
            let mid = back.sample(sx + nx * pull, sy + ny * pull);
            let mut rgb = if pull < 0.25 {
                mid // innen: keine Brechung, ein Blick genügt
            } else {
                let (far, near) = (1.0 + look.chroma, 1.0 - look.chroma);
                let red = back.sample(sx + nx * pull * far, sy + ny * pull * far)[0];
                let blue = back.sample(sx + nx * pull * near, sy + ny * pull * near)[2];
                [red, mid[1], blue]
            };
            let grey = rgb[0] * 0.3 + rgb[1] * 0.59 + rgb[2] * 0.11;
            for c in &mut rgb {
                *c = grey + (*c - grey) * look.saturation;
            }
            // Lichtkante: feiner heller Rand, oben etwas kräftiger (Licht von oben).
            let rim = (1.0 - depth / 2.0).clamp(0.0, 1.0) * (0.26 + 0.2 * (-ny).max(0.0));
            let glow = edge.powi(3) * 0.09;
            let light = (rim + glow) * 255.0;
            let to_u8 = |v: f32| ((v + light).clamp(0.0, 255.0) * alpha) as u8;
            px.copy_from_slice(&[to_u8(rgb[2]), to_u8(rgb[1]), to_u8(rgb[0]), (alpha * 255.0) as u8]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Linke Hälfte rot, rechte blau (Bildschirm 0..200, Bild 1:1).
    fn split() -> Backdrop {
        let (w, h) = (200, 100);
        let pixels = (0..w * h).map(|i| if i % w < 100 { [255.0, 0.0, 0.0] } else { [0.0, 0.0, 255.0] }).collect();
        Backdrop { width: w, height: h, left: 0.0, top: 0.0, scale: 1.0, pixels }
    }

    #[test]
    fn abstand_innen_negativ_aussen_positiv() {
        let rects = [(0, 0, 100, 50)];
        assert!(distance(&rects, 10.0, 50.0, 25.0).0 < -20.0);
        assert!(distance(&rects, 10.0, 120.0, 25.0).0 > 0.0);
        let (_, nx, _) = distance(&rects, 10.0, 98.0, 25.0);
        assert!(nx > 0.9, "rechter Rand zeigt nach rechts");
    }

    #[test]
    fn grenzen_der_formen() {
        assert_eq!(bounds(&[(10, 20, 50, 60), (40, 5, 90, 30)], 80, 100), Some((10, 5, 80, 60)));
        assert_eq!(bounds(&[], 80, 100), None);
        assert_eq!(bounds(&[(5, 5, 5, 40)], 80, 100), None);
    }

    #[test]
    fn rand_holt_hintergrund_von_draussen() {
        let back = split();
        // Glas rechts neben der Grenze (x 104..180): sein linker Rand sieht nach links ins Rot.
        let rects = [(0, 0, 76, 60)];
        let target = Target { origin: (104, 20), width: 76, height: 60, rects: &rects, radius: 8.0, neck: None };
        let look = Look { band: 20.0, strength: 0.6, saturation: 1.0, chroma: 0.12 };
        let mut out = vec![0u8; 76 * 60 * 4];
        paint(&back, &target, &look, &mut out, (0, 0, 76, 60));
        let at = |x: usize, y: usize| out[(y * 76 + x) * 4..(y * 76 + x) * 4 + 4].to_vec();
        assert!(at(1, 30)[2] > 100, "Rand links zeigt Rot von draußen: {:?}", at(1, 30));
        assert!(at(38, 30)[2] < 30 && at(38, 30)[0] > 200, "Mitte bleibt blau: {:?}", at(38, 30));
        assert_eq!(at(38, 30)[3], 255);
    }

    #[test]
    fn ausserhalb_durchsichtig() {
        let back = split();
        let rects = [(10, 10, 30, 30)];
        let target = Target { origin: (0, 0), width: 40, height: 40, rects: &rects, radius: 4.0, neck: None };
        let mut out = vec![9u8; 40 * 40 * 4];
        paint(&back, &target, &Look { band: 8.0, strength: 0.5, saturation: 1.2, chroma: 0.12 }, &mut out, (0, 0, 40, 40));
        assert_eq!(&out[0..4], &[0, 0, 0, 0]);
    }

    #[test]
    fn weichzeichnen_verwischt_die_grenze() {
        let mut back = split();
        back.blur(6);
        let mid = back.pixels[50 * 200 + 100];
        assert!(mid[0] > 60.0 && mid[2] > 60.0, "Grenze gemischt: {mid:?}");
        assert!(back.pixels[50 * 200 + 10][0] > 250.0, "weit weg unverändert");
    }
}
