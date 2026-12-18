//! Musik-Pegel für den Musik-Modus: aus dem Ton (Mono-Samples) werden ~30-mal pro Sekunde
//! drei Werte 0..1 – Bass, Mitten, Höhen. Damit pulsiert der Leuchtrand und die Balken
//! in „Läuft gerade“ hüpfen. Reine Rechnung ohne Windows, getestet.
//!
//! Aufteilung mit einfachen Tiefpässen (wie ein Equalizer mit drei Reglern):
//! Bass < 150 Hz, Mitten 150–2000 Hz, Höhen darüber.
//! Lautstärke-unabhängig: jeder Wert wird durch seinen eigenen, langsam vergessenden
//! Höchstwert geteilt – leise und laute Lieder bewegen den Rand gleich stark.

use serde::Serialize;

#[derive(Debug, Clone, Copy, PartialEq, Serialize)]
pub struct Levels {
    pub bass: f32,
    pub mid: f32,
    pub high: f32,
}

/// Wie oft pro Sekunde ein Wert herauskommt.
pub const RATE_HZ: f32 = 30.0;
const BASS_HZ: f32 = 150.0;
const MID_HZ: f32 = 2000.0;
/// Höchstwert vergisst pro Takt so viel (bei 30 Hz: nach ~4 s halbiert).
const PEAK_DECAY: f32 = 0.995;
/// Unter diesem Effektivwert gilt es als Stille (kein Rauschen hochverstärken).
const SILENCE: f32 = 1e-4;
/// Bezug eines Bands: mindestens dieser Anteil vom lautesten Band.
const BAND_FLOOR: f32 = 0.25;

pub struct Meter {
    bass_alpha: f32,
    mid_alpha: f32,
    low: f32,
    low_mid: f32,
    sums: [f32; 3],
    count: usize,
    window: usize,
    peaks: [f32; 3],
}

impl Meter {
    pub fn new(sample_rate: u32) -> Self {
        let rate = sample_rate.max(1) as f32;
        let alpha = |cutoff: f32| 1.0 - (-2.0 * std::f32::consts::PI * cutoff / rate).exp();
        Self {
            bass_alpha: alpha(BASS_HZ),
            mid_alpha: alpha(MID_HZ),
            low: 0.0,
            low_mid: 0.0,
            sums: [0.0; 3],
            count: 0,
            window: ((rate / RATE_HZ) as usize).max(1),
            peaks: [SILENCE; 3],
        }
    }

    /// Ein Sample (Mono, -1..1) verarbeiten; nach jedem Zeitfenster kommen neue Pegel heraus.
    pub fn push(&mut self, sample: f32) -> Option<Levels> {
        let x = if sample.is_finite() { sample } else { 0.0 };
        self.low += self.bass_alpha * (x - self.low);
        self.low_mid += self.mid_alpha * (x - self.low_mid);
        let bands = [self.low, self.low_mid - self.low, x - self.low_mid];
        for (sum, band) in self.sums.iter_mut().zip(bands) {
            *sum += band * band;
        }
        self.count += 1;
        if self.count < self.window {
            return None;
        }
        let rms = self.sums.map(|sum| (sum / self.count as f32).sqrt());
        for (peak, value) in self.peaks.iter_mut().zip(rms) {
            *peak = (*peak * PEAK_DECAY).max(value).max(SILENCE);
        }
        // Ein fast leeres Band nicht bis „voll“ hochrechnen: höchstens auf ein Viertel
        // des lautesten Bands beziehen.
        let loudest = self.peaks.iter().copied().fold(SILENCE, f32::max);
        let mut values = [0.0; 3];
        for i in 0..3 {
            let reference = self.peaks[i].max(loudest * BAND_FLOOR);
            values[i] = if rms[i] < SILENCE { 0.0 } else { (rms[i] / reference).clamp(0.0, 1.0) };
        }
        self.sums = [0.0; 3];
        self.count = 0;
        Some(Levels { bass: values[0], mid: values[1], high: values[2] })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const RATE: u32 = 48_000;

    /// Sinuston einer Frequenz durch den Messer schicken, letzte Pegel zurück.
    fn feed(meter: &mut Meter, freq: f32, amplitude: f32, seconds: f32) -> Levels {
        let mut last = None;
        for n in 0..(RATE as f32 * seconds) as usize {
            let t = n as f32 / RATE as f32;
            if let Some(levels) = meter.push(amplitude * (2.0 * std::f32::consts::PI * freq * t).sin()) {
                last = Some(levels);
            }
        }
        last.expect("mindestens ein Zeitfenster")
    }

    #[test]
    fn delivers_about_thirty_values_per_second() {
        let mut meter = Meter::new(RATE);
        let count = (0..RATE).filter(|_| meter.push(0.1).is_some()).count();
        assert_eq!(count, 30);
    }

    #[test]
    fn low_tone_is_bass_high_tone_is_treble() {
        let mut meter = Meter::new(RATE);
        let bass = feed(&mut meter, 60.0, 0.5, 1.0);
        assert!(bass.bass > 0.8, "{bass:?}");
        assert!(bass.high < 0.3, "{bass:?}");

        let mut meter = Meter::new(RATE);
        let treble = feed(&mut meter, 6000.0, 0.5, 1.0);
        assert!(treble.high > 0.8, "{treble:?}");
        assert!(treble.bass < 0.3, "{treble:?}");
    }

    #[test]
    fn quiet_and_loud_songs_move_the_same() {
        let quiet = feed(&mut Meter::new(RATE), 60.0, 0.02, 1.0);
        let loud = feed(&mut Meter::new(RATE), 60.0, 0.8, 1.0);
        assert!((quiet.bass - loud.bass).abs() < 0.1, "{quiet:?} / {loud:?}");
    }

    #[test]
    fn silence_stays_zero_and_garbage_is_ignored() {
        let mut meter = Meter::new(RATE);
        let mut last = None;
        for n in 0..RATE {
            let sample = if n % 2 == 0 { 0.0 } else { f32::NAN };
            if let Some(levels) = meter.push(sample) {
                last = Some(levels);
            }
        }
        assert_eq!(last, Some(Levels { bass: 0.0, mid: 0.0, high: 0.0 }));
    }

    #[test]
    fn a_drop_after_loud_music_shows_as_lower_level() {
        let mut meter = Meter::new(RATE);
        feed(&mut meter, 60.0, 0.8, 1.0);
        let after = feed(&mut meter, 60.0, 0.2, 0.1);
        assert!(after.bass < 0.5, "{after:?}");
    }
}
