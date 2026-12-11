//! Loudness normalization (ITU-R BS.1770 K-weighting + LUFS).
//!
//! Measures momentary (400 ms) and integrated loudness per block and smoothly
//! rides gain toward the target LUFS. Includes a silence gate so background
//! noise is never boosted during pauses. Allocation-free inside `process_block`.

use crate::audio::dsp::{db_to_lin, StereoBiquad};

const DEFAULT_BLOCK_SAMPLES: f32 = 256.0;

#[inline]
fn power_to_lufs(mean_square: f32) -> f32 {
    if mean_square <= 1e-10 {
        -70.0
    } else {
        (10.0 * mean_square.log10() - 0.691).clamp(-70.0, 6.0)
    }
}

pub struct LoudnessNormalizer {
    fs: f32,
    hp: StereoBiquad,
    hs: StereoBiquad,
    /// Ring buffer of block mean-square power covering ~400 ms (~75 blocks @ 48 kHz / 256)
    power_ring: Vec<f32>,
    ring_pos: usize,
    ring_sum: f32,
    ring_len: usize,
    integrated_power: f32,
    integrated_blocks: usize,
    gain_env: f32,
    target_lufs: f32,
    max_gain_db: f32,
    min_gain_db: f32,
}

impl LoudnessNormalizer {
    pub fn new(fs: f32) -> Self {
        let ring_len = ((0.400 * fs / DEFAULT_BLOCK_SAMPLES).round() as usize).clamp(16, 256);
        let mut hp = StereoBiquad::bypass();
        hp.set_highpass(fs, 38.0, 0.707);
        let mut hs = StereoBiquad::bypass();
        hs.set_highshelf(fs, 1680.0, 4.0); // BS.1770 stage-1 head-model +4 dB high shelf
        Self {
            fs,
            hp,
            hs,
            power_ring: vec![0.0; ring_len],
            ring_pos: 0,
            ring_sum: 0.0,
            ring_len,
            integrated_power: 0.0,
            integrated_blocks: 0,
            gain_env: 1.0,
            target_lufs: -14.0,
            max_gain_db: 12.0,
            min_gain_db: -24.0,
        }
    }

    pub fn reset(&mut self) {
        self.power_ring.fill(0.0);
        self.ring_pos = 0;
        self.ring_sum = 0.0;
        self.integrated_power = 0.0;
        self.integrated_blocks = 0;
        self.gain_env = 1.0;
        self.hp = StereoBiquad::bypass();
        self.hp.set_highpass(self.fs, 38.0, 0.707);
        self.hs = StereoBiquad::bypass();
        self.hs.set_highshelf(self.fs, 1680.0, 4.0);
    }

    pub fn set_target(&mut self, lufs: f32) {
        self.target_lufs = lufs.clamp(-40.0, -5.0);
    }

    /// Returns `(momentary_lufs, integrated_lufs, gain_lin)`.
    pub fn process_block(&mut self, buf_l: &[f32], buf_r: &[f32]) -> (f32, f32, f32) {
        let n = buf_l.len().min(buf_r.len());
        if n == 0 {
            return (-70.0, -70.0, self.gain_env);
        }

        let mut power_sum = 0.0_f32;
        for i in 0..n {
            let (l2, r2) = self.hp.process(buf_l[i], buf_r[i]);
            let (l3, r3) = self.hs.process(l2, r2);
            // ITU-R BS.1770 stereo sum of channel mean-squares
            power_sum += l3 * l3 + r3 * r3;
        }
        let block_power = power_sum / n as f32;

        // O(1) running sum over 400 ms ring
        let old = self.power_ring[self.ring_pos];
        self.power_ring[self.ring_pos] = block_power;
        self.ring_pos = (self.ring_pos + 1) % self.ring_len;
        self.ring_sum = (self.ring_sum - old + block_power).max(0.0);

        let momentary_power = self.ring_sum / self.ring_len as f32;
        let momentary_lufs = power_to_lufs(momentary_power);

        // Gated integrated loudness (ignore blocks below -55 LUFS)
        if power_to_lufs(block_power) > -55.0 {
            self.integrated_power = self.integrated_power * 0.992 + block_power * 0.008;
            self.integrated_blocks = self.integrated_blocks.saturating_add(1);
        }
        let int_norm = if self.integrated_blocks > 0 {
            let bias = (1.0 - 0.992_f32.powi(self.integrated_blocks.min(1000) as i32)).max(1e-6);
            self.integrated_power / bias
        } else {
            0.0
        };
        let integrated_lufs = power_to_lufs(int_norm);

        // Gain riding with silence gate: below -50 LUFS gently relax toward unity (1.0)
        let block_sec = n as f32 / self.fs.max(8000.0);
        let target_gain = if momentary_lufs < -50.0 {
            1.0
        } else {
            let error_db = (self.target_lufs - momentary_lufs)
                .clamp(self.min_gain_db, self.max_gain_db);
            db_to_lin(error_db)
        };

        let time_const = if target_gain < self.gain_env { 0.120 } else { 0.400 };
        let coeff = 1.0 - (-block_sec / time_const).exp();
        self.gain_env += (target_gain - self.gain_env) * coeff;
        self.gain_env = self.gain_env.clamp(0.0625, 4.0);

        (momentary_lufs, integrated_lufs, self.gain_env)
    }

    pub fn momentary_lufs(&self) -> f32 {
        power_to_lufs(self.ring_sum / self.ring_len as f32)
    }
}
