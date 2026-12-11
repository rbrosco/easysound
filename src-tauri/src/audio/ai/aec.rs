//! Acoustic Echo Cancellation (AEC).
//!
//! Removes echo caused by system audio (monitor) leaking back into the mic.
//! Implements a properly normalized LMS (NLMS) adaptive filter per channel
//! with double-talk detection + residual nonlinear suppression. Allocation-free.

use crate::audio::dsp::{db_to_lin, lin_to_db};

const AEC_TAPS: usize = 128; // ~2.7 ms @ 48 kHz

pub struct AecProcessor {
    w_l: [f32; AEC_TAPS],
    w_r: [f32; AEC_TAPS],
    x_l: [f32; AEC_TAPS],
    x_r: [f32; AEC_TAPS],
    x_idx: usize,
    mu: f32,
    suppress: f32,
    px_l: f32,
    px_r: f32,
    atten_env: f32,
    enabled: bool,
    depth_db: f32,
}

#[derive(Debug, Clone, Default)]
pub struct AecReport {
    pub erl_db: f32,
    pub res_db: f32,
}

impl AecProcessor {
    pub fn new(_fs: f32) -> Self {
        Self {
            w_l: [0.0; AEC_TAPS],
            w_r: [0.0; AEC_TAPS],
            x_l: [0.0; AEC_TAPS],
            x_r: [0.0; AEC_TAPS],
            x_idx: 0,
            mu: 0.12,
            suppress: 0.5,
            px_l: 1e-4,
            px_r: 1e-4,
            atten_env: 1.0,
            enabled: false,
            depth_db: -24.0,
        }
    }

    pub fn reset(&mut self) {
        self.w_l = [0.0; AEC_TAPS];
        self.w_r = [0.0; AEC_TAPS];
        self.x_l = [0.0; AEC_TAPS];
        self.x_r = [0.0; AEC_TAPS];
        self.x_idx = 0;
        self.px_l = 1e-4;
        self.px_r = 1e-4;
        self.atten_env = 1.0;
    }

    pub fn set_enabled(&mut self, e: bool) {
        self.enabled = e;
    }

    pub fn set_depth(&mut self, db: f32) {
        self.depth_db = db.clamp(-48.0, -6.0);
    }

    pub fn set_suppress(&mut self, s: f32) {
        self.suppress = s.clamp(0.0, 1.0);
    }

    /// `mic_l/mic_r` = microphone input (cleaned in-place).
    /// `ref_l/ref_r` = reference (speaker/monitor) output signal.
    pub fn process_block(
        &mut self,
        mic_l: &mut [f32],
        mic_r: &mut [f32],
        ref_l: &[f32],
        ref_r: &[f32],
    ) -> AecReport {
        let n = mic_l.len().min(mic_r.len()).min(ref_l.len().min(ref_r.len()));
        if n == 0 || !self.enabled {
            return AecReport::default();
        }

        // Pre-compute block reference & mic energy for double-talk detection
        let mut ref_energy = 0.0_f32;
        let mut mic_energy = 0.0_f32;
        for i in 0..n {
            ref_energy += ref_l[i] * ref_l[i] + ref_r[i] * ref_r[i];
            mic_energy += mic_l[i] * mic_l[i] + mic_r[i] * mic_r[i];
        }
        let inv_2n = 1.0 / (2.0 * n as f32);
        let ref_mean = ref_energy * inv_2n;
        let mic_mean = mic_energy * inv_2n;

        // Only adapt NLMS weights when reference is active and not overwhelmed by near-end speech
        let ref_active = ref_mean > 1e-6;
        let double_talk = mic_mean > ref_mean * 3.0;
        let adapt = ref_active && !double_talk;

        let depth_lin = db_to_lin(self.depth_db);
        // Stronger suppress -> closer to depth_lin; 0.0 suppress -> 1.0 (no residual cut)
        let target_atten = if ref_active && !double_talk {
            1.0 - (1.0 - depth_lin) * self.suppress
        } else {
            1.0
        };

        let mut echo_energy = 0.0_f32;
        let mut res_energy = 0.0_f32;

        for i in 0..n {
            self.x_l[self.x_idx] = ref_l[i];
            self.x_r[self.x_idx] = ref_r[i];

            // FIR echo estimate
            let mut y_l = 0.0_f32;
            let mut y_r = 0.0_f32;
            for k in 0..AEC_TAPS {
                let idx = (self.x_idx + AEC_TAPS - k) % AEC_TAPS;
                y_l += self.w_l[k] * self.x_l[idx];
                y_r += self.w_r[k] * self.x_r[idx];
            }

            let e_l = mic_l[i] - y_l;
            let e_r = mic_r[i] - y_r;

            // Update per-channel reference power
            self.px_l = 0.995 * self.px_l + 0.005 * ref_l[i] * ref_l[i];
            self.px_r = 0.995 * self.px_r + 0.005 * ref_r[i] * ref_r[i];

            if adapt {
                // Proper NLMS normalization over all AEC_TAPS
                let denom_l = (AEC_TAPS as f32 * self.px_l) + 1e-3;
                let denom_r = (AEC_TAPS as f32 * self.px_r) + 1e-3;
                let step_l = self.mu * e_l / denom_l;
                let step_r = self.mu * e_r / denom_r;

                for k in 0..AEC_TAPS {
                    let idx = (self.x_idx + AEC_TAPS - k) % AEC_TAPS;
                    let wl = self.w_l[k] * 0.9999 + step_l * self.x_l[idx];
                    let wr = self.w_r[k] * 0.9999 + step_r * self.x_r[idx];
                    self.w_l[k] = if wl.is_finite() { wl.clamp(-2.0, 2.0) } else { 0.0 };
                    self.w_r[k] = if wr.is_finite() { wr.clamp(-2.0, 2.0) } else { 0.0 };
                }
            }

            // Smooth residual echo attenuation
            self.atten_env = self.atten_env * 0.98 + target_atten * 0.02;
            let out_l = if e_l.is_finite() { e_l * self.atten_env } else { 0.0 };
            let out_r = if e_r.is_finite() { e_r * self.atten_env } else { 0.0 };

            mic_l[i] = out_l;
            mic_r[i] = out_r;

            echo_energy += y_l * y_l + y_r * y_r;
            res_energy += out_l * out_l + out_r * out_r;

            self.x_idx = (self.x_idx + 1) % AEC_TAPS;
        }

        let erl = if echo_energy > 1e-12 && ref_energy > 1e-12 {
            lin_to_db((ref_energy / echo_energy).sqrt().max(1e-6))
        } else {
            0.0
        };
        let res = if ref_energy > 1e-12 {
            lin_to_db((res_energy / ref_energy).sqrt().max(1e-6))
        } else {
            0.0
        };

        AecReport {
            erl_db: erl.clamp(-60.0, 60.0),
            res_db: res.clamp(-60.0, 0.0),
        }
    }
}
