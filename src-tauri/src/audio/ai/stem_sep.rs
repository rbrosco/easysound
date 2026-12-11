//! Stem / source separation.
//!
//! Splits a stereo block into 4 stems (vocals, drums, bass, other) using
//! band-split + transient detection, then remixes them with user-controlled
//! gains. Real-time safe: fixed one-pole filters, no FFT allocation per block.
//! A neural ONNX/candle backend can replace the band-split later.

use crate::audio::dsp::StereoBiquad;

struct OnePole {
    z: f32,
    coeff: f32,
}

impl OnePole {
    fn new(fs: f32, cutoff_hz: f32, kind: FilterKind) -> Self {
        let c = match kind {
            FilterKind::Low => {
                let x = cutoff_hz / fs;
                (2.0 * std::f32::consts::PI * x) / (1.0 + 2.0 * std::f32::consts::PI * x)
            }
            FilterKind::High => {
                let x = cutoff_hz / fs;
                1.0 / (1.0 + 2.0 * std::f32::consts::PI * x)
            }
        };
        Self { z: 0.0, coeff: c.clamp(0.0, 0.999) }
    }
    #[inline]
    fn lp(&mut self, x: f32) -> f32 {
        self.z = self.coeff * x + (1.0 - self.coeff) * self.z;
        self.z
    }
    #[inline]
    fn hp(&mut self, x: f32) -> f32 {
        let y = self.lp(x);
        x - y
    }
}

enum FilterKind {
    Low,
    High,
}

struct TransientDetector {
    env: f32,
    peak: f32,
}

impl TransientDetector {
    fn new() -> Self {
        Self { env: 0.0, peak: 0.0 }
    }
    #[inline]
    fn detect(&mut self, x: f32) -> f32 {
        let ax = x.abs();
        self.env = self.env * 0.8 + ax * 0.2;
        self.peak = self.peak * 0.98 + ax * 0.02;
        if self.peak > 1e-6 {
            (ax / self.peak).clamp(0.0, 2.0)
        } else {
            0.0
        }
    }
}

pub struct StemSeparator {
    fs: f32,
    bass_lp: OnePole,
    drums_hp: OnePole,
    drums_tr: TransientDetector,
    voc_hp: OnePole,
    voc_lp: OnePole,
}

#[derive(Debug, Clone, Default)]
pub struct StemGains {
    pub vocals: f32,
    pub drums: f32,
    pub bass: f32,
    pub other: f32,
}

#[derive(Debug, Clone, Default)]
pub struct Stems {
    pub vocals: f32,
    pub drums: f32,
    pub bass: f32,
    pub other: f32,
}

impl StemSeparator {
    pub fn new(fs: f32) -> Self {
        Self {
            fs,
            bass_lp: OnePole::new(fs, 150.0, FilterKind::Low),
            drums_hp: OnePole::new(fs, 3000.0, FilterKind::High),
            drums_tr: TransientDetector::new(),
            voc_hp: OnePole::new(fs, 300.0, FilterKind::High),
            voc_lp: OnePole::new(fs, 3400.0, FilterKind::Low),
        }
    }
    pub fn reset(&mut self) {
        self.bass_lp = OnePole::new(self.fs, 150.0, FilterKind::Low);
        self.drums_hp = OnePole::new(self.fs, 3000.0, FilterKind::High);
        self.drums_tr = TransientDetector::new();
        self.voc_hp = OnePole::new(self.fs, 300.0, FilterKind::High);
        self.voc_lp = OnePole::new(self.fs, 3400.0, FilterKind::Low);
    }

    /// Process one block in-place: separate into 4 stems, remix with `gains`,
    /// and return the per-stem energy detected (0..1). Applies the remix as a
    /// gain factor on the mid signal so the stereo image is preserved.
    pub fn process(&mut self, buf_l: &mut [f32], buf_r: &mut [f32], gains: &StemGains) -> Stems {
        let n = buf_l.len().min(buf_r.len());
        let gv = gains.vocals.clamp(0.0, 2.0);
        let gd = gains.drums.clamp(0.0, 2.0);
        let gb = gains.bass.clamp(0.0, 2.0);
        let go = gains.other.clamp(0.0, 2.0);

        let mut e_v = 0.0_f32;
        let mut e_d = 0.0_f32;
        let mut e_b = 0.0_f32;
        let mut e_m = 0.0_f32;

        for i in 0..n {
            let l = buf_l[i];
            let r = buf_r[i];
            let m = (l + r) * 0.5;

            let bass = self.bass_lp.lp(m);
            let drums_raw = self.drums_hp.hp(m);
            let drums = drums_raw.abs() * (0.4 + 0.6 * self.drums_tr.detect(drums_raw));
            let voc = self.voc_lp.lp(self.voc_hp.hp(m));

            e_b += bass * bass;
            e_d += drums * drums;
            e_v += voc * voc;
            e_m += m * m;

            let other = (m - bass - drums - voc).clamp(-1.0, 1.0);
            let remixed = bass * gb + drums * gd + voc * gv + other * go;

            let gain = if m.abs() > 1e-6 {
                (remixed / m).clamp(0.1, 3.0)
            } else {
                1.0
            };
            buf_l[i] = l * gain;
            buf_r[i] = r * gain;
        }

        let n_f = n as f32;
        let total = (e_m / n_f.max(1.0)).sqrt().max(1e-9);
        Stems {
            vocals: ((e_v / n_f.max(1.0)).sqrt() / total).clamp(0.0, 1.0),
            drums: ((e_d / n_f.max(1.0)).sqrt() / total).clamp(0.0, 1.0),
            bass: ((e_b / n_f.max(1.0)).sqrt() / total).clamp(0.0, 1.0),
            other: 1.0,
        }
    }
}
