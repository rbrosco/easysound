//! Acoustic Echo Cancellation (AEC).
//!
//! Removes echo caused by system audio (monitor) leaking back into the mic.
//! Implements a normalized LMS (NLMS) adaptive filter per channel + residual
//! nonlinear suppression. Runs per block, fixed filter length, allocation-free.
//!
//! Reference signal = the strip's own output (what the speakers play);
//! error signal = mic input minus the adaptive-filter estimate.

const AEC_TAPS: usize = 128; // ~2.7 ms @ 48 kHz; enough for room echo

pub struct AecProcessor {
    fs: f32,
    // Adaptive filter coefficients per channel
    w_l: [f32; AEC_TAPS],
    w_r: [f32; AEC_TAPS],
    // Delay lines (reference)
    x_l: [f32; AEC_TAPS],
    x_r: [f32; AEC_TAPS],
    x_idx: usize,
    // Step size
    mu: f32,
    // Residual suppression (spectral subtraction style) strength
    suppress: f32,
    // Energy smoothers for normalization
    px_l: f32,
    px_r: f32,
    enabled: bool,
    depth_db: f32, // how deep to cut residual echo
}

#[derive(Debug, Clone, Default)]
pub struct AecReport {
    pub erl_db: f32,  // echo return loss
    pub res_db: f32,  // residual echo level
}

impl AecProcessor {
    pub fn new(fs: f32) -> Self {
        Self {
            fs,
            w_l: [0.0; AEC_TAPS],
            w_r: [0.0; AEC_TAPS],
            x_l: [0.0; AEC_TAPS],
            x_r: [0.0; AEC_TAPS],
            x_idx: 0,
            mu: 0.05,
            suppress: 0.5,
            px_l: 1e-9,
            px_r: 1e-9,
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
        self.px_l = 1e-9;
        self.px_r = 1e-9;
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

    /// `mic` = microphone input (to be cleaned, in place). `ref_l/ref_r` =
    /// reference (loudspeaker) signal. Returns an AecReport.
    pub fn process_block(
        &mut self,
        mic_l: &mut [f32],
        mic_r: &mut [f32],
        ref_l: &[f32],
        ref_r: &[f32],
    ) -> AecReport {
        let n = mic_l.len().min(mic_r.len()).min(ref_l.len().min(ref_r.len()));
        if n == 0 || !self.enabled {
            return AecReport { erl_db: 0.0, res_db: 0.0 };
        }

        let mut echo_energy = 0.0_f32;
        let mut res_energy = 0.0_f32;
        let mut ref_energy = 0.0_f32;

        for i in 0..n {
            // Shift reference into delay line
            self.x_l[self.x_idx] = ref_l[i];
            self.x_r[self.x_idx] = ref_r[i];

            // FIR filter output = echo estimate
            let mut y_l = 0.0_f32;
            let mut y_r = 0.0_f32;
            for k in 0..AEC_TAPS {
                let idx = (self.x_idx + AEC_TAPS - k) % AEC_TAPS;
                y_l += self.w_l[k] * self.x_l[idx];
                y_r += self.w_r[k] * self.x_r[idx];
            }

            // Error = mic - echo estimate (cleaned signal)
            let e_l = mic_l[i] - y_l;
            let e_r = mic_r[i] - y_r;

            // NLMS update: w += mu * e * x / (px + eps)
            let px_l = self.px_l.max(1e-9);
            let px_r = self.px_r.max(1e-9);
            let step_l = self.mu * e_l / px_l;
            let step_r = self.mu * e_r / px_r;
            for k in 0..AEC_TAPS {
                let idx = (self.x_idx + AEC_TAPS - k) % AEC_TAPS;
                self.w_l[k] += step_l * self.x_l[idx];
                self.w_r[k] += step_r * self.x_r[idx];
            }
            // Coeff leak to prevent drift
            for k in 0..AEC_TAPS {
                self.w_l[k] *= 0.9999;
                self.w_r[k] *= 0.9999;
            }

            // Update reference energy (moving average)
            let rl = ref_l[i].abs();
            let rr = ref_r[i].abs();
            self.px_l = 0.999 * self.px_l + 0.001 * rl * rl;
            self.px_r = 0.999 * self.px_r + 0.001 * rr * rr;
            ref_energy += rl * rl + rr * rr;

            // Residual nonlinear suppression: cut when echo likely present
            let echo_likely = ref_energy / n as f32 > 1e-6;
            let atten = if echo_likely {
                db_to_lin(self.depth_db) * (1.0 - self.suppress) + self.suppress
            } else {
                1.0
            };
            let out_l = e_l * atten;
            let out_r = e_r * atten;

            mic_l[i] = out_l;
            mic_r[i] = out_r;

            echo_energy += y_l * y_l + y_r * y_r;
            res_energy += out_l * out_l + out_r * out_r;

            // Advance delay index (circular)
            self.x_idx = (self.x_idx + 1) % AEC_TAPS;
        }

        let n_f = n as f32;
        let erl = if echo_energy > 1e-12 {
            lin_to_db((ref_energy / echo_energy).max(1e-9))
        } else {
            0.0
        };
        let res = if ref_energy > 1e-12 {
            lin_to_db((res_energy / ref_energy).max(1e-9))
        } else {
            0.0
        };

        AecReport {
            erl_db: erl.clamp(-60.0, 60.0),
            res_db: res.clamp(-60.0, 0.0),
        }
    }
}

fn db_to_lin(db: f32) -> f32 {
    if db <= -59.9 {
        0.0
    } else {
        10.0_f32.powf(db / 20.0)
    }
}
fn lin_to_db(lin: f32) -> f32 {
    if lin <= 1e-6 {
        -120.0
    } else {
        20.0 * lin.log10()
    }
}
