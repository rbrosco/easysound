//! Loudness normalization (ITU-R BS.1770-style K-weighting + LUFS).
//!
//! Measures momentary loudness per block and rides a gain to the target LUFS.
//! Allocation-free, per-block. K-weighting approximated with a high-shelf +
//! highpass.

use crate::audio::dsp::{db_to_lin, lin_to_db, StereoBiquad};

pub struct LoudnessNormalizer {
    fs: f32,
    // K-weighting pre-filter: highpass + high shelf
    hp: StereoBiquad,
    hs: StereoBiquad,
    // Momentary loudness buffer (400 ms) of block power
    power_ring: Vec<f32>,
    ring_pos: usize,
    ring_len: usize,
    // Integrated (program) loudness accumulator
    integrated_power: f32,
    integrated_blocks: usize,
    // Smooth gain riding
    gain_env: f32,
    target_lufs: f32,
    max_gain_db: f32,
    min_gain_db: f32,
}

impl LoudnessNormalizer {
    pub fn new(fs: f32) -> Self {
        let ring_len = ((fs * 0.400) as usize).max(256);
        let mut hp = StereoBiquad::bypass();
        hp.set_highpass(fs, 38.0, 0.707); // K-weighting highpass
        let mut hs = StereoBiquad::bypass();
        hs.set_highshelf(fs, 1680.0, 1.0); // +1 dB shelf approx
        Self {
            fs,
            hp,
            hs,
            power_ring: vec![0.0; ring_len],
            ring_pos: 0,
            ring_len,
            integrated_power: 1e-9,
            integrated_blocks: 0,
            gain_env: 1.0,
            target_lufs: -14.0,
            max_gain_db: 12.0,
            min_gain_db: -24.0,
        }
    }
    pub fn reset(&mut self) {
        let ring_len = ((self.fs * 0.400) as usize).max(256);
        self.power_ring = vec![0.0; ring_len];
        self.ring_pos = 0;
        self.integrated_power = 1e-9;
        self.integrated_blocks = 0;
        self.gain_env = 1.0;
        self.hp = StereoBiquad::bypass();
        self.hp.set_highpass(self.fs, 38.0, 0.707);
        self.hs = StereoBiquad::bypass();
        self.hs.set_highshelf(self.fs, 1680.0, 1.0);
    }

    pub fn set_target(&mut self, lufs: f32) {
        self.target_lufs = lufs.clamp(-40.0, -5.0);
    }

    /// Returns (momentary_lufs, integrated_lufs, gain_lin).
    pub fn process_block(&mut self, buf_l: &[f32], buf_r: &[f32]) -> (f32, f32, f32) {
        let n = buf_l.len().min(buf_r.len());
        let mut power_sum = 0.0_f32;
        for i in 0..n {
            let mut l = buf_l[i];
            let mut r = buf_r[i];
            // K-weighting
            let (l2, r2) = self.hp.process(l, r);
            let (l3, r3) = self.hs.process(l2, r2);
            let m = (l3 + r3) * 0.5;
            power_sum += m * m;
        }
        let block_power = if n > 0 { power_sum / n as f32 } else { 0.0 };

        // Momentary: 400 ms window mean power -> dBFS -> LUFS (approx +0.691 offset)
        self.power_ring[self.ring_pos] = block_power;
        self.ring_pos = (self.ring_pos + 1) % self.ring_len;
        let momentary_power: f32 = self.power_ring.iter().sum::<f32>() / self.ring_len as f32;
        let momentary_lufs = lin_to_db(momentary_power.max(1e-12)) + 0.691;

        // Integrated (program)
        self.integrated_power =
            self.integrated_power * 0.99 + block_power * 0.01;
        self.integrated_blocks += 1;
        let integrated_power = self.integrated_power
            / (1.0 - 0.99_f32.powi(self.integrated_blocks as i32)).max(1e-9);
        let integrated_lufs = lin_to_db(integrated_power.max(1e-12)) + 0.691;

        // Gain riding: error = target - momentary, slew-limited
        let error_db = (self.target_lufs - momentary_lufs).clamp(self.min_gain_db, self.max_gain_db);
        let target_gain = db_to_lin(error_db);
        let block_sec = n as f32 / self.fs;
        let coeff = 1.0 - (-block_sec / 0.100).exp(); // 100 ms smooth
        self.gain_env += (target_gain - self.gain_env) * coeff;

        (momentary_lufs, integrated_lufs, self.gain_env.clamp(0.0, 4.0))
    }

    pub fn momentary_lufs(&self) -> f32 {
        let p: f32 = self.power_ring.iter().sum::<f32>() / self.ring_len as f32;
        lin_to_db(p.max(1e-12)) + 0.691
    }
}
