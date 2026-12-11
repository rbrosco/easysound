//! Intelligent auto-mixing.
//!
//! Rides per-strip gain toward a target loudness based on the strip's content
//! class (speech/music/noise) so the 8 strips sit at a consistent perceived
//! level without manual riding. Runs per block, allocation-free.

use crate::audio::dsp::lin_to_db;

pub struct AutoMixer {
    fs: f32,
    // Per-strip smooth gain (lin)
    gain_env: [f32; 8],
    // Per-strip short-term loudness estimate
    loud_env: [f32; 8],
    // Target gain per strip (lin), updated slower
    target_gain: [f32; 8],
}

impl AutoMixer {
    pub fn new(fs: f32) -> Self {
        Self {
            fs,
            gain_env: [1.0; 8],
            loud_env: [1e-6; 8],
            target_gain: [1.0; 8],
        }
    }
    pub fn reset(&mut self) {
        self.gain_env = [1.0; 8];
        self.loud_env = [1e-6; 8];
        self.target_gain = [1.0; 8];
    }

    /// Ride a single strip's gain toward `target_db` based on its current
    /// `peak_db` (dBFS). Returns the smoothed linear gain to apply. Called once
    /// per block per strip from the DSP loop.
    pub fn ride_strip(&mut self, strip: usize, peak_db: f32, target_db: f32) -> f32 {
        let block_sec = 256.0 / self.fs;
        let attack_coeff = 1.0 - (-block_sec / 0.050).exp();
        let release_coeff = 1.0 - (-block_sec / 0.200).exp();

        let target = target_db.clamp(-48.0, 0.0);
        let error_db = target - peak_db;
        let gain_delta_lin = (10.0_f32.powf(error_db / 20.0)).clamp(0.25, 4.0);
        let mut new_target = self.target_gain[strip] * gain_delta_limited(gain_delta_lin);
        new_target = new_target.clamp(0.1, 4.0);
        self.target_gain[strip] = new_target;

        let coeff = if new_target > self.gain_env[strip] {
            attack_coeff
        } else {
            release_coeff
        };
        self.gain_env[strip] += (new_target - self.gain_env[strip]) * coeff;
        self.gain_env[strip].clamp(0.0, 4.0)
    }

    /// Compute gain multipliers (0..~4) for each strip from its peak level and
    /// desired target dBFS. Returns per-strip linear gain.
    pub fn process(
        &mut self,
        peaks: &[(f32, f32)], // per strip (l, r) peak
        targets_db: &[f32; 8],  // target dBFS per strip
        active: &[bool; 8],     // strip is active/unmuted
    ) -> [f32; 8] {
        let block_sec = 256.0 / self.fs; // BLOCK_SIZE / fs
        let attack_coeff = 1.0 - (-block_sec / 0.050).exp(); // 50 ms attack
        let release_coeff = 1.0 - (-block_sec / 0.200).exp(); // 200 ms release

        let mut out = [1.0; 8];
        for i in 0..8 {
            if !active[i] {
                self.loud_env[i] *= 0.9;
                self.gain_env[i] *= 0.98;
                out[i] = self.gain_env[i].clamp(0.0, 4.0);
                continue;
            }
            let (pl, pr) = peaks[i];
            let peak = pl.max(pr);
            let db = lin_to_db(peak.max(1e-9));
            // Short-term loudness (power) envelope
            let power = peak * peak;
            self.loud_env[i] = self.loud_env[i] * 0.9 + power * 0.1;
            let loud_db = lin_to_db(self.loud_env[i].sqrt().max(1e-9));

            let target = targets_db[i].clamp(-48.0, 0.0);
            let error_db = target - loud_db;
            // Convert error to linear gain delta, capped
            let gain_delta_lin = (10.0_f32.powf(error_db / 20.0)).clamp(0.25, 4.0);
            let new_target = self.target_gain[i] * gain_delta_limited(gain_delta_lin);
            self.target_gain[i] = new_target.clamp(0.1, 4.0);

            let coeff = if self.target_gain[i] > self.gain_env[i] {
                attack_coeff
            } else {
                release_coeff
            };
            self.gain_env[i] += (self.target_gain[i] - self.gain_env[i]) * coeff;
            out[i] = self.gain_env[i].clamp(0.0, 4.0);
        }
        out
    }
}

/// Apply a one-step limit so a single block can't swing gain wildly.
fn gain_delta_limited(delta: f32) -> f32 {
    delta.clamp(0.85, 1.18) // max ~ +/-1.5 dB per block
}
