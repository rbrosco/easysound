//! Automatic EQ.
//!
//! Analyzes the long-term spectral balance of a strip using dedicated analysis
//! filters (separate from the corrective EQ chain) and applies a gentle,
//! slowly-adapting corrective curve (low shelf + presence peaking + high shelf).
//! Allocation-free per block.

use crate::audio::dsp::StereoBiquad;

pub struct AutoEq {
    fs: f32,
    // Dedicated analysis filters (never mutate the audio path)
    ana_low: StereoBiquad,
    ana_mid: StereoBiquad,
    ana_high: StereoBiquad,
    // Corrective EQ filters applied to audio
    low_shelf: StereoBiquad,
    presence: StereoBiquad,
    high_shelf: StereoBiquad,
    // Last applied gains to avoid unnecessary coefficient recalculations
    last_low_db: f32,
    last_mid_db: f32,
    last_high_db: f32,
    // Smoothed band energy ratios (low, mid, high)
    band_acc: [f32; 3],
    target_low_db: f32,
    target_mid_db: f32,
    target_high_db: f32,
    strength: f32,
    adapt_count: u32,
}

#[derive(Debug, Clone, Default)]
pub struct AutoEqCurve {
    pub low_db: f32,
    pub mid_db: f32,
    pub high_db: f32,
}

impl AutoEq {
    pub fn new(fs: f32) -> Self {
        let mut ana_low = StereoBiquad::bypass();
        ana_low.set_lowpass(fs, 250.0, 0.707);

        let mut ana_mid = StereoBiquad::bypass();
        ana_mid.set_bandpass(fs, 1200.0, 0.75);

        let mut ana_high = StereoBiquad::bypass();
        ana_high.set_highpass(fs, 4500.0, 0.707);

        Self {
            fs,
            ana_low,
            ana_mid,
            ana_high,
            low_shelf: StereoBiquad::bypass(),
            presence: StereoBiquad::bypass(),
            high_shelf: StereoBiquad::bypass(),
            last_low_db: 0.0,
            last_mid_db: 0.0,
            last_high_db: 0.0,
            band_acc: [0.34, 0.38, 0.28],
            target_low_db: 0.0,
            target_mid_db: 0.0,
            target_high_db: 0.0,
            strength: 0.5,
            adapt_count: 0,
        }
    }

    pub fn reset(&mut self) {
        self.ana_low = StereoBiquad::bypass();
        self.ana_low.set_lowpass(self.fs, 250.0, 0.707);
        self.ana_mid = StereoBiquad::bypass();
        self.ana_mid.set_bandpass(self.fs, 1200.0, 0.75);
        self.ana_high = StereoBiquad::bypass();
        self.ana_high.set_highpass(self.fs, 4500.0, 0.707);
        self.low_shelf = StereoBiquad::bypass();
        self.presence = StereoBiquad::bypass();
        self.high_shelf = StereoBiquad::bypass();
        self.last_low_db = 0.0;
        self.last_mid_db = 0.0;
        self.last_high_db = 0.0;
        self.band_acc = [0.34, 0.38, 0.28];
        self.target_low_db = 0.0;
        self.target_mid_db = 0.0;
        self.target_high_db = 0.0;
        self.adapt_count = 0;
    }

    pub fn set_strength(&mut self, s: f32) {
        self.strength = s.clamp(0.0, 1.0);
    }

    /// Analyze the block's 3-band spectral balance and return a gentle corrective curve.
    pub fn analyze(&mut self, buf_l: &[f32], buf_r: &[f32]) -> AutoEqCurve {
        let n = buf_l.len().min(buf_r.len());
        if n == 0 {
            return AutoEqCurve::default();
        }

        let mut low_e = 0.0_f32;
        let mut mid_e = 0.0_f32;
        let mut high_e = 0.0_f32;
        let mut total_e = 0.0_f32;

        for i in 0..n {
            let l = buf_l[i];
            let r = buf_r[i];
            total_e += (l * l + r * r) * 0.5;
            let (ll, rr) = self.ana_low.process(l, r);
            let (ml, mr) = self.ana_mid.process(l, r);
            let (hl, hr) = self.ana_high.process(l, r);
            low_e += (ll * ll + rr * rr) * 0.5;
            mid_e += (ml * ml + mr * mr) * 0.5;
            high_e += (hl * hl + hr * hr) * 0.5;
        }

        let rms = (total_e / n as f32).sqrt();
        // Only adapt spectral balance when audio is meaningfully present (> -50 dBFS)
        if rms > 0.003 {
            let l_rms = (low_e / n as f32).sqrt();
            let m_rms = (mid_e / n as f32).sqrt();
            let h_rms = (high_e / n as f32).sqrt();
            let sum = (l_rms + m_rms + h_rms).max(1e-9);

            self.band_acc[0] = self.band_acc[0] * 0.985 + (l_rms / sum) * 0.015;
            self.band_acc[1] = self.band_acc[1] * 0.985 + (m_rms / sum) * 0.015;
            self.band_acc[2] = self.band_acc[2] * 0.985 + (h_rms / sum) * 0.015;

            self.adapt_count = self.adapt_count.wrapping_add(1);
            // Smoothly update target curve every ~40 blocks (~210 ms)
            if self.adapt_count % 40 == 0 {
                // Reference balanced broadcast/music ratios: ~34% low, 38% mid, 28% high
                let desired_low = ((0.34 - self.band_acc[0]) * 12.0).clamp(-5.0, 5.0);
                let desired_mid = ((0.38 - self.band_acc[1]) * 10.0).clamp(-4.0, 4.0);
                let desired_high = ((0.28 - self.band_acc[2]) * 12.0).clamp(-5.0, 5.0);

                self.target_low_db = self.target_low_db * 0.75 + desired_low * 0.25;
                self.target_mid_db = self.target_mid_db * 0.75 + desired_mid * 0.25;
                self.target_high_db = self.target_high_db * 0.75 + desired_high * 0.25;
            }
        }

        AutoEqCurve {
            low_db: (self.target_low_db * self.strength).clamp(-6.0, 6.0),
            mid_db: (self.target_mid_db * self.strength).clamp(-6.0, 6.0),
            high_db: (self.target_high_db * self.strength).clamp(-6.0, 6.0),
        }
    }

    /// Apply a corrective curve in place. Only updates filter coefficients when changed.
    pub fn apply(&mut self, buf_l: &mut [f32], buf_r: &mut [f32], curve: &AutoEqCurve) {
        let l_db = curve.low_db.clamp(-6.0, 6.0);
        let m_db = curve.mid_db.clamp(-6.0, 6.0);
        let h_db = curve.high_db.clamp(-6.0, 6.0);

        if (l_db - self.last_low_db).abs() > 0.08 {
            if l_db.abs() < 0.08 {
                self.low_shelf.set_bypass();
                self.last_low_db = 0.0;
            } else {
                self.low_shelf.set_lowshelf(self.fs, 140.0, l_db);
                self.last_low_db = l_db;
            }
        }
        if (m_db - self.last_mid_db).abs() > 0.08 {
            if m_db.abs() < 0.08 {
                self.presence.set_bypass();
                self.last_mid_db = 0.0;
            } else {
                self.presence.set_peaking(self.fs, 2800.0, 1.1, m_db);
                self.last_mid_db = m_db;
            }
        }
        if (h_db - self.last_high_db).abs() > 0.08 {
            if h_db.abs() < 0.08 {
                self.high_shelf.set_bypass();
                self.last_high_db = 0.0;
            } else {
                self.high_shelf.set_highshelf(self.fs, 6500.0, h_db);
                self.last_high_db = h_db;
            }
        }

        let n = buf_l.len().min(buf_r.len());
        for i in 0..n {
            let (l1, r1) = self.low_shelf.process(buf_l[i], buf_r[i]);
            let (l2, r2) = self.presence.process(l1, r1);
            let (l3, r3) = self.high_shelf.process(l2, r2);
            buf_l[i] = l3;
            buf_r[i] = r3;
        }
    }
}
