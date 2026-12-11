//! Intelligent auto-mixing.
//!
//! Rides per-strip gain toward a target loudness based on the strip's content
//! class (speech/music/noise) so strips sit at a consistent perceived level
//! without manual riding. Includes a noise gate so silence is never boosted.
//! Runs per block, allocation-free.

use crate::audio::dsp::{db_to_lin, lin_to_db};
use crate::state::NUM_STRIPS;

pub struct AutoMixer {
    fs: f32,
    /// Per-strip smoothed linear gain
    gain_env: [f32; NUM_STRIPS],
    /// Per-strip short-term RMS power envelope
    power_env: [f32; NUM_STRIPS],
}

impl AutoMixer {
    pub fn new(fs: f32) -> Self {
        Self {
            fs,
            gain_env: [1.0; NUM_STRIPS],
            power_env: [1e-9; NUM_STRIPS],
        }
    }

    pub fn reset(&mut self) {
        self.gain_env = [1.0; NUM_STRIPS];
        self.power_env = [1e-9; NUM_STRIPS];
    }

    /// Ride a single strip's gain toward `target_db` based on its current
    /// pre-automix level `level_db` (dBFS). Returns a stable smoothed linear gain.
    pub fn ride_strip(&mut self, strip: usize, level_db: f32, target_db: f32) -> f32 {
        let idx = strip.min(NUM_STRIPS - 1);
        let block_sec = 256.0 / self.fs.max(8000.0);
        let attack_coeff = 1.0 - (-block_sec / 0.080).exp(); // 80 ms gain reduction
        let release_coeff = 1.0 - (-block_sec / 0.350).exp(); // 350 ms gain recovery

        // Smooth level envelope (power domain)
        let lin = db_to_lin(level_db.clamp(-90.0, 6.0));
        let p = lin * lin;
        self.power_env[idx] = self.power_env[idx] * 0.88 + p * 0.12;
        let env_db = lin_to_db(self.power_env[idx].sqrt().max(1e-6));

        // Noise gate: do not amplify silence/room noise below -50 dBFS
        let desired_gain = if env_db < -50.0 {
            1.0
        } else {
            let target = target_db.clamp(-48.0, -3.0);
            let needed_db = (target - env_db).clamp(-18.0, 12.0);
            db_to_lin(needed_db)
        };

        let coeff = if desired_gain < self.gain_env[idx] {
            attack_coeff
        } else {
            release_coeff
        };
        self.gain_env[idx] += (desired_gain - self.gain_env[idx]) * coeff;
        self.gain_env[idx].clamp(0.125, 4.0)
    }

    /// Compute gain multipliers for all strips at once.
    pub fn process(
        &mut self,
        peaks: &[(f32, f32)],
        targets_db: &[f32; NUM_STRIPS],
        active: &[bool; NUM_STRIPS],
    ) -> [f32; NUM_STRIPS] {
        let mut out = [1.0; NUM_STRIPS];
        for i in 0..NUM_STRIPS.min(peaks.len()) {
            if !active[i] {
                self.gain_env[i] += (1.0 - self.gain_env[i]) * 0.05;
                out[i] = self.gain_env[i];
                continue;
            }
            let (pl, pr) = peaks[i];
            let peak = pl.max(pr);
            let level_db = lin_to_db(peak.max(1e-6));
            out[i] = self.ride_strip(i, level_db, targets_db[i]);
        }
        out
    }
}
