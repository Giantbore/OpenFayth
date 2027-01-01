//! What a mouth does while a voice plays, heard from the voice itself: it works in every language, with or without subtitles.
//!
//! The lips follow three things that are cheap to hear: how loud the voice is (how far the mouth opens), and where its
//! strength lies. A jaw held low raises the first resonance of the mouth ("a"); rounded lips stifle everything above it
//! ("o", "oo"); stretched lips leave a hole there, and strength higher up ("ee"). Hisses ("s", "f") are said with the teeth
//! nearly closed.

/// Shape of a speaking mouth, 0 to 1 each.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Mouth { pub open: f32, pub round: f32, pub wide: f32 }

const RATE: f32 = 48_000.0;
/// Bands listened to: middle in Hz, width as a share of the middle. First resonance low then high, second one low then high, hisses.
const BANDS: [(f32, f32); 5] = [(320.0, 0.8), (760.0, 0.6), (1400.0, 0.6), (2600.0, 0.6), (6000.0, 0.7)];
/// Below this level (of 32768) a voice is silence, whatever it was before.
const SILENCE: f32 = 90.0;
/// The loudest moments set the scale; it comes down by half in about three seconds.
const PEAK_FALL: f32 = 0.9954;

/// Band-pass filter, run twice for steep sides: about ten multiplications per sample.
#[derive(Clone, Copy, Default)]
struct Band { pass: f32, back: [f32; 2], stages: [[f32; 4]; 2] }

impl Band {
    fn new((middle, width): (f32, f32)) -> Band {
        let (sin, cos) = (std::f32::consts::TAU * middle / RATE).sin_cos();
        let (alpha, unit) = (sin * width / 2.0, 1.0 + sin * width / 2.0);
        Band { pass: alpha / unit, back: [-2.0 * cos / unit, (1.0 - alpha) / unit], stages: Default::default() }
    }
    fn next(&mut self, mut x: f32) -> f32 {
        for [x1, x2, y1, y2] in &mut self.stages {
            let y = self.pass * (x - *x2) - self.back[0] * *y1 - self.back[1] * *y2;
            (*x2, *x1, *y2, *y1) = (*x1, x, *y1, y);
            x = y;
        }
        x
    }
}

#[derive(Clone)]
pub struct Listener { bands: [Band; 5], peak: f32 }

impl Default for Listener { fn default() -> Self { Listener { bands: BANDS.map(Band::new), peak: 0.0 } } }

impl Listener {
    /// The voice during one frame of the game (mono, 48 kHz).
    pub fn listen(&mut self, voice: &[f32]) -> Mouth {
        if voice.is_empty() { return Mouth::default(); }
        let [first, middle, second, high, hiss] = self.bands.each_mut().map(|band| (voice.iter().map(|&x| band.next(x).powi(2)).sum::<f32>() / voice.len() as f32).sqrt());
        let voiced = (first * first + middle * middle + second * second).sqrt();
        self.peak = (self.peak * PEAK_FALL).max(voiced).max(4.0 * SILENCE);
        if voiced.max(hiss) < SILENCE { return Mouth::default(); }
        let loud = (voiced / self.peak).clamp(0.0, 1.0);
        // Share of the first resonance that sits high: 0 for "ee" and "oo", 1 for "a".
        let low_jaw = ((middle / (first + middle + 1.0) - 0.22) / 0.4).clamp(0.0, 1.0);
        let bright = (second + 1.6 * high) / (first + middle + 1.0);
        let whisper = (hiss / (voiced + hiss + 1.0) - 0.35).max(0.0) * 1.5;
        let voice_part = (1.0 - whisper).clamp(0.0, 1.0);
        let open = loud.powf(0.6) * (0.45 + 0.55 * low_jaw) * voice_part;
        // Said quietly, a sound has hardly any shape.
        let shaped = (loud * 3.0).min(1.0);
        let round = ((0.26 - bright) / 0.16).clamp(0.0, 1.0) * (1.0 - 0.6 * low_jaw) * shaped * voice_part;
        let wide = (((bright - 0.42) / 0.5).clamp(0.0, 1.0) * (1.0 - low_jaw) * shaped).max(whisper.min(0.6));
        Mouth { open: if open < 0.08 { 0.0 } else { open.min(1.0) }, round, wide }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A throat at 120 Hz through two resonances.
    fn vowel(first: f32, second: f32, strength: f32) -> Vec<f32> {
        let harmonic = |f: f32| { let peak = |c: f32, w: f32| 1.0 / (1.0 + ((f - c) / w).powi(2)); peak(first, 90.0) + 0.5 * peak(second, 130.0) };
        (0..4800).map(|n| (1..30).map(|k| { let f = 120.0 * k as f32; harmonic(f) * (std::f32::consts::TAU * f * n as f32 / RATE).sin() }).sum::<f32>() * strength).collect()
    }
    fn heard(first: f32, second: f32) -> Mouth { let mut l = Listener::default(); vowel(first, second, 6000.0).chunks(960).map(|c| l.listen(c)).last().unwrap() }

    #[test]
    fn vowels_have_their_shape() {
        let (a, ee, oo) = (heard(750.0, 1250.0), heard(290.0, 2300.0), heard(310.0, 800.0));
        println!("a {a:?}\nee {ee:?}\noo {oo:?}");
        assert!(a.open > 1.4 * ee.open && a.open > 1.3 * oo.open);
        assert!(oo.round > 0.4 && oo.round > ee.round + 0.3 && oo.round > a.round + 0.2);
        assert!(ee.wide > 0.4 && ee.wide > a.wide + 0.3 && oo.wide < 0.1);
    }

    #[test]
    fn silence_closes_the_mouth() {
        let mut l = Listener::default();
        l.listen(&vowel(750.0, 1250.0, 6000.0));
        l.listen(&[0.0; 960]);
        assert_eq!(l.listen(&[0.0; 960]), Mouth::default());
    }
}
