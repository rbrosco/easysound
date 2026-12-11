//! AI-assisted mastering.
//!
//! Suggests and applies a mastering chain (compressor + EQ + limiter) based on
//! the measured program loudness and a chosen preset (-14 / -23 / -16 / -8
//! LUFS). Runs on the master bus per block, allocation-free.

use crate::audio::dsp::{db_to_lin, lin_to_db, StereoBiquad};
use crate::audio::ai::loudness::LoudnessNormalizer;
use crate::audio::ai::MasteringPreset;

pub struct MasteringChain {
    fs: f32,
    loudness: LoudnessNormalizer,
    // Compressor envelope
    comp_env: f32,
    comp_ratio: f32,
    comp_thresh_db: f32,
    comp_makeup: f32,
    comp_att: f32,
    comp_rel: f32,
    // EQ curve applied post-comp
    eq_low: StereoBiquad,
    eq_high: StereoBiquad,
    eq_low_db: f32,
    eq_high_db: f32,
    // Limiter ceiling
    ceiling_db: f32,
    // Current preset / strength
    preset: MasteringPreset,
    strength: f32,
}

impl MasteringChain {
    pub fn new(fs: f32) -> Self {
        let mut loudness = LoudnessNormalizer::new(fs);
        loudness.set_target(MasteringPreset::Broadcast.target_lufs());
        Self {
            fs,
            loudness,
            comp_env: 0.0,
            comp_ratio: 2.0,
            comp_thresh_db: -12.0,
            comp_makeup: 1.0,
            comp_att: 0.0,
            comp_rel: 0.0,
            eq_low: StereoBiquad::bypass(),
            eq_high: StereoBiquad::bypass(),
            eq_low_db: 0.0,
            eq_high_db: 0.0,
            ceiling_db: -1.0,
            preset: MasteringPreset::Broadcast,
            strength: 0.5,
        }
    }
    pub fn reset(&mut self) {
        self.loudness.reset();
        self.comp_env = 0.0;
        self.eq_low = StereoBiquad::bypass();
        self.eq_high = StereoBiquad::bypass();
    }

    pub fn set_preset(&mut self, p: MasteringPreset) {
        self.preset = p;
        self.loudness.set_target(p.target_lufs());
        self.recompute_chain();
    }
    pub fn set_strength(&mut self, s: f32) {
        self.strength = s.clamp(0.0, 1.0);
        self.recompute_chain();
    }
    pub fn set_ceiling(&mut self, db: f32) {
        self.ceiling_db = db.clamp(-6.0, -0.1);
    }

    fn recompute_chain(&mut self) {
        let t = self.preset.target_lufs();
        let s = self.strength;
        match self.preset {
            MasteringPreset::Broadcast => {
                // Dialogue-focused: gentle comp, slight presence lift
                self.comp_ratio = 2.0 + s * 2.0;      // 2:1 .. 4:1
                self.comp_thresh_db = -16.0 - s * 8.0; // -16 .. -24
                self.comp_makeup = db_to_lin(s * 2.0);
                self.eq_low_db = -1.0 * s;          // slight bass cut
                self.eq_high_db = 1.0 * s;          // slight presence lift
                self.ceiling_db = -2.0;
            }
            MasteringPreset::Streaming => {
                self.comp_ratio = 1.5 + s * 2.5;    // 1.5:1 .. 4:1
                self.comp_thresh_db = -12.0 - s * 6.0;
                self.comp_makeup = db_to_lin(s * 3.0);
                self.eq_low_db = 0.0;
                self.eq_high_db = 1.5 * s;
                self.ceiling_db = -1.0;
            }
            MasteringPreset::Cd => {
                self.comp_ratio = 2.5 + s * 3.5;    // 2.5:1 .. 6:1
                self.comp_thresh_db = -10.0 - s * 5.0;
                self.comp_makeup = db_to_lin(s * 4.0);
                self.eq_low_db = 0.5 * s;
                self.eq_high_db = 1.0 * s;
                self.ceiling_db = -0.5;
            }
            MasteringPreset::Loud => {
                self.comp_ratio = 4.0 + s * 4.0;    // 4:1 .. 8:1
                self.comp_thresh_db = -6.0 - s * 10.0;
                self.comp_makeup = db_to_lin(s * 6.0);
                self.eq_low_db = 1.0 * s;
                self.eq_high_db = 2.0 * s;
                self.ceiling_db = -0.3;
            }
        }
        self.comp_att = (-1.0 / (0.008 * self.fs)).exp();
        self.comp_rel = (-1.0 / (0.120 * self.fs)).exp();
    }

    /// Process one block on the master bus: loudness measure -> gain ride ->
    /// compressor -> EQ -> limiter. Returns (momentary_lufs, integrated_lufs, out_gain_db).
    pub fn process_block(
        &mut self,
        buf_l: &mut [f32],
        buf_r: &mut [f32],
    ) -> (f32, f32, f32) {
        let n = buf_l.len().min(buf_r.len());
        if n == 0 {
            return (0.0, 0.0, 0.0);
        }

        // 1. Measure loudness + ride gain
        let (mom_lufs, int_lufs, loud_gain) = self.loudness.process_block(buf_l, buf_r);

        // Apply loudness gain lightly (strength-scales so it doesn't fight the fader)
        let gain_lin = 1.0 + (loud_gain - 1.0) * self.strength;
        let gain_lin = gain_lin.clamp(0.1, 4.0);

        // 2. Compressor
        let block_sec = n as f32 / self.fs;
        let mut max_gr = 0.0_f32;
        for i in 0..n {
            let mut l = buf_l[i] * gain_lin;
            let mut r = buf_r[i] * gain_lin;
            let det = l.abs().max(r.abs());
            if det > self.comp_env {
                self.comp_env = self.comp_att * self.comp_env + (1.0 - self.comp_att) * det;
            } else {
                self.comp_env = self.comp_rel * self.comp_env + (1.0 - self.comp_rel) * det;
            }
            let env_db = lin_to_db(self.comp_env.max(1e-9));
            if env_db > self.comp_thresh_db {
                let over = env_db - self.comp_thresh_db;
                let gr_db = over * (1.0 - 1.0 / self.comp_ratio.max(1.0));
                let gr_lin = db_to_lin(-gr_db);
                l *= gr_lin * self.comp_makeup;
                r *= gr_lin * self.comp_makeup;
                max_gr = max_gr.max(gr_db);
            } else {
                l *= self.comp_makeup;
                r *= self.comp_makeup;
            }
            buf_l[i] = l;
            buf_r[i] = r;
        }
        let _ = max_gr;

        // 3. EQ (low shelf + high shelf) applied per-block via biquads
        if self.eq_low_db.abs() > 0.05 {
            self.eq_low
                .set_lowshelf(self.fs, 120.0, self.eq_low_db.clamp(-6.0, 6.0));
        }
        if self.eq_high_db.abs() > 0.05 {
            self.eq_high
                .set_highshelf(self.fs, 6500.0, self.eq_high_db.clamp(-6.0, 6.0));
        }
        for i in 0..n {
            let (l, r) = self.eq_low.process(buf_l[i], buf_r[i]);
            let (l, r) = self.eq_high.process(l, r);
            buf_l[i] = l;
            buf_r[i] = r;
        }

        // 4. Limiter (soft ceiling)
        let ceil_lin = db_to_lin(self.ceiling_db);
        for i in 0..n {
            if buf_l[i].abs() > ceil_lin {
                buf_l[i] = ceil_lin * (buf_l[i] / ceil_lin).tanh();
            }
            if buf_r[i].abs() > ceil_lin {
                buf_r[i] = ceil_lin * (buf_r[i] / ceil_lin).tanh();
            }
        }

        let out_gain_db = lin_to_db(gain_lin);
        (mom_lufs, int_lufs, out_gain_db)
    }

    pub fn momentary_lufs(&self) -> f32 {
        self.loudness.momentary_lufs()
    }
}
