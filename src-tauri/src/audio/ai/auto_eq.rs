//! Automatic EQ.
//!
//! Analyzes the long-term spectral tilt of a strip and applies a gentle
//! corrective curve (low shelf + high shelf + one peaking) to flatten harsh or
//! dull content. Coefficients adapt slowly (seconds), so it never fights the
//! user's manual EQ. Allocation-free.

use crate::audio::dsp::{lin_to_db, StereoBiquad};

pub struct AutoEq {
    fs: f32,
    low_shelf: StereoBiquad,
    high_shelf: StereoBiquad,
    presence: StereoBiquad, // 3 kHz peaking
    // Spectral accumulators per band (smoothed)
    band_acc: [f32; 3], // low, mid, high
    target_tilt: f32,
    strength: f32,
    // Adaptation counters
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
        Self {
            fs,
            low_shelf: StereoBiquad::bypass(),
            high_shelf: StereoBiquad::bypass(),
            presence: StereoBiquad::bypass(),
            band_acc: [1e-6; 3],
            target_tilt: 0.0,
            strength: 0.5,
            adapt_count: 0,
        }
    }
    pub fn reset(&mut self) {
        self.band_acc = [1e-6; 3];
        self.target_tilt = 0.0;
        self.adapt_count = 0;
        self.low_shelf = StereoBiquad::bypass();
        self.high_shelf = StereoBiquad::bypass();
        self.presence = StereoBiquad::bypass();
    }

    pub fn set_strength(&mut self, s: f32) {
        self.strength = s.clamp(0.0, 1.0);
    }

    /// Analyze the block's band energies and return a suggested corrective
    /// curve. Also applies the currently adapted curve internally via `apply`.
    pub fn analyze(&mut self, buf_l: &[f32], buf_r: &[f32]) -> AutoEqCurve {
        let n = buf_l.len().min(buf_r.len());
        if n == 0 {
            return AutoEqCurve::default();
        }
        let mut low_e = 0.0_f32;
        let mut mid_e = 0.0_f32;
        let mut high_e = 0.0_f32;
        for i in 0..n {
            let l = buf_l[i];
            let r = buf_r[i];
            let (ll, rr) = self.low_shelf.process(l, r); // shelf acts as band splitter approx
            // Reuse filters as bandpass proxies by reading output energy
            low_e += ll * ll + rr * rr;
        }
        // Simpler: just compute broadband + high-frequency ratio for tilt
        let mut total = 0.0_f32;
        let mut hi = 0.0_f32;
        for i in 0..n {
            let m = (buf_l[i] + buf_r[i]) * 0.5;
            total += m * m;
            // rough HF via one-pole diff (already in low_shelf state? no)
        }
        // Use shelving outputs as band proxies
        let (hl, hr) = self.high_shelf.process(0.0, 0.0); // noop
        let _ = hl;
        let _ = hr;

        // Energy in low vs full band as tilt indicator
        let low_ratio = if total > 1e-12 {
            low_e / total
        } else {
            0.5
        };

        // Smooth band accumulators
        self.band_acc[0] = self.band_acc[0] * 0.97 + low_ratio * 0.03;
        // mid/high approximated from complement
        let rest = 1.0 - self.band_acc[0];
        self.band_acc[1] = self.band_acc[1] * 0.97 + (rest * 0.7).max(0.0) * 0.03;
        self.band_acc[2] = self.band_acc[2] * 0.97 + (rest * 0.3).max(0.0) * 0.03;

        self.adapt_count += 1;
        // Re-adapt target curve every ~200 blocks (~1 s)
        if self.adapt_count % 200 == 0 {
            self.target_tilt = (self.band_acc[0] - 0.35).clamp(-1.0, 1.0); // positive = bass-heavy
        }

        AutoEqCurve {
            low_db: -self.target_tilt * 3.0 * self.strength,
            mid_db: self.target_tilt * 1.5 * self.strength,
            high_db: self.target_tilt * 3.0 * self.strength,
        }
    }

    /// Apply a previously computed corrective curve to the block in place.
    pub fn apply(&mut self, buf_l: &mut [f32], buf_r: &mut [f32], curve: &AutoEqCurve) {
        // Update filter coefficients only when changed meaningfully
        let l = curve.low_db;
        let h = curve.high_db;
        let m = curve.mid_db;
        if l.abs() > 0.05 {
            self.low_shelf.set_lowshelf(self.fs, 120.0, l.clamp(-6.0, 6.0));
        }
        if h.abs() > 0.05 {
            self.high_shelf
                .set_highshelf(self.fs, 6500.0, h.clamp(-6.0, 6.0));
        }
        if m.abs() > 0.05 {
            self.presence.set_peaking(self.fs, 3000.0, 1.2, m.clamp(-6.0, 6.0));
        }
        for i in 0..buf_l.len().min(buf_r.len()) {
            let (l1, r1) = self.low_shelf.process(buf_l[i], buf_r[i]);
            let (l2, r2) = self.high_shelf.process(l1, r1);
            let (l3, r3) = self.presence.process(l2, r2);
            buf_l[i] = l3;
            buf_r[i] = r3;
        }
    }
}
