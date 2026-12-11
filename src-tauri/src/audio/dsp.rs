use std::collections::VecDeque;
use std::f32::consts::PI;
use nnnoiseless::DenoiseState;
use rustfft::{FftPlanner, num_complex::Complex};
use crate::state::{AtmosMode, BusMode, EQ_FREQUENCIES, IntellipanMode};

#[inline]
pub fn db_to_lin(db: f32) -> f32 {
    if db <= -59.9 {
        0.0
    } else {
        10.0_f32.powf(db / 20.0)
    }
}

#[inline]
pub fn lin_to_db(lin: f32) -> f32 {
    if lin <= 1e-6 {
        -120.0
    } else {
        20.0 * lin.log10()
    }
}

/// Stereo Direct Form II Transposed Biquad Filter (RBJ Audio EQ Cookbook)
#[derive(Debug, Clone)]
pub struct StereoBiquad {
    b0: f32,
    b1: f32,
    b2: f32,
    a1: f32,
    a2: f32,
    z1_l: f32,
    z2_l: f32,
    z1_r: f32,
    z2_r: f32,
}

impl Default for StereoBiquad {
    fn default() -> Self {
        Self::bypass()
    }
}

impl StereoBiquad {
    pub fn bypass() -> Self {
        Self {
            b0: 1.0, b1: 0.0, b2: 0.0, a1: 0.0, a2: 0.0,
            z1_l: 0.0, z2_l: 0.0, z1_r: 0.0, z2_r: 0.0,
        }
    }

    pub fn set_bypass(&mut self) {
        self.b0 = 1.0; self.b1 = 0.0; self.b2 = 0.0; self.a1 = 0.0; self.a2 = 0.0;
    }

    pub fn set_highpass(&mut self, fs: f32, freq: f32, q: f32) {
        if freq <= 5.0 {
            self.set_bypass();
            return;
        }
        let f = freq.clamp(15.0, fs * 0.45);
        let w0 = 2.0 * PI * f / fs;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.1));
        let a0 = 1.0 + alpha;
        self.b0 = ((1.0 + cos_w0) * 0.5) / a0;
        self.b1 = -(1.0 + cos_w0) / a0;
        self.b2 = ((1.0 + cos_w0) * 0.5) / a0;
        self.a1 = (-2.0 * cos_w0) / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    pub fn set_lowpass(&mut self, fs: f32, freq: f32, q: f32) {
        let f = freq.clamp(20.0, fs * 0.45);
        let w0 = 2.0 * PI * f / fs;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.1));
        let a0 = 1.0 + alpha;
        self.b0 = ((1.0 - cos_w0) * 0.5) / a0;
        self.b1 = (1.0 - cos_w0) / a0;
        self.b2 = ((1.0 - cos_w0) * 0.5) / a0;
        self.a1 = (-2.0 * cos_w0) / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    pub fn set_bandpass(&mut self, fs: f32, freq: f32, q: f32) {
        let f = freq.clamp(20.0, fs * 0.45);
        let w0 = 2.0 * PI * f / fs;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.1));
        let a0 = 1.0 + alpha;
        self.b0 = alpha / a0;
        self.b1 = 0.0;
        self.b2 = -alpha / a0;
        self.a1 = (-2.0 * cos_w0) / a0;
        self.a2 = (1.0 - alpha) / a0;
    }

    pub fn set_peaking(&mut self, fs: f32, freq: f32, q: f32, gain_db: f32) {
        if gain_db.abs() < 0.05 {
            self.set_bypass();
            return;
        }
        let f = freq.clamp(18.0, fs * 0.46);
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * f / fs;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / (2.0 * q.max(0.2));
        let a0 = 1.0 + alpha / a;
        self.b0 = (1.0 + alpha * a) / a0;
        self.b1 = (-2.0 * cos_w0) / a0;
        self.b2 = (1.0 - alpha * a) / a0;
        self.a1 = (-2.0 * cos_w0) / a0;
        self.a2 = (1.0 - alpha / a) / a0;
    }

    pub fn set_lowshelf(&mut self, fs: f32, freq: f32, gain_db: f32) {
        if gain_db.abs() < 0.05 {
            self.set_bypass();
            return;
        }
        let f = freq.clamp(20.0, fs * 0.4);
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * f / fs;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / 2.0 * (2.0_f32).sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
        let a0 = (a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        self.b0 = (a * ((a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha)) / a0;
        self.b1 = (2.0 * a * ((a - 1.0) - (a + 1.0) * cos_w0)) / a0;
        self.b2 = (a * ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha)) / a0;
        self.a1 = (-2.0 * ((a - 1.0) + (a + 1.0) * cos_w0)) / a0;
        self.a2 = ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha) / a0;
    }

    pub fn set_highshelf(&mut self, fs: f32, freq: f32, gain_db: f32) {
        if gain_db.abs() < 0.05 {
            self.set_bypass();
            return;
        }
        let f = freq.clamp(100.0, fs * 0.45);
        let a = 10.0_f32.powf(gain_db / 40.0);
        let w0 = 2.0 * PI * f / fs;
        let cos_w0 = w0.cos();
        let alpha = w0.sin() / 2.0 * (2.0_f32).sqrt();
        let two_sqrt_a_alpha = 2.0 * a.sqrt() * alpha;
        let a0 = (a + 1.0) - (a - 1.0) * cos_w0 + two_sqrt_a_alpha;
        self.b0 = (a * ((a + 1.0) + (a - 1.0) * cos_w0 + two_sqrt_a_alpha)) / a0;
        self.b1 = (-2.0 * a * ((a - 1.0) + (a + 1.0) * cos_w0)) / a0;
        self.b2 = (a * ((a + 1.0) + (a - 1.0) * cos_w0 - two_sqrt_a_alpha)) / a0;
        self.a1 = (2.0 * ((a - 1.0) - (a + 1.0) * cos_w0)) / a0;
        self.a2 = ((a + 1.0) - (a - 1.0) * cos_w0 - two_sqrt_a_alpha) / a0;
    }

    #[inline]
    pub fn process(&mut self, l: f32, r: f32) -> (f32, f32) {
        let yl = self.b0 * l + self.z1_l;
        self.z1_l = self.b1 * l - self.a1 * yl + self.z2_l;
        self.z2_l = self.b2 * l - self.a2 * yl;

        let yr = self.b0 * r + self.z1_r;
        self.z1_r = self.b1 * r - self.a1 * yr + self.z2_r;
        self.z2_r = self.b2 * r - self.a2 * yr;

        // Denormal protection
        if self.z1_l.abs() < 1e-20 { self.z1_l = 0.0; }
        if self.z2_l.abs() < 1e-20 { self.z2_l = 0.0; }
        if self.z1_r.abs() < 1e-20 { self.z1_r = 0.0; }
        if self.z2_r.abs() < 1e-20 { self.z2_r = 0.0; }

        (yl, yr)
    }
}

/// Real-Time RNNoise Neural Network Noise Suppressor (480-sample 10ms frames @ 48 kHz)
/// Identical algorithm to OBS Studio's RNNoise suppressor, running natively in pure Rust!
pub struct RnnoiseProcessor {
    state_l: Box<DenoiseState<'static>>,
    state_r: Box<DenoiseState<'static>>,
    in_l: VecDeque<f32>,
    in_r: VecDeque<f32>,
    out_l: VecDeque<f32>,
    out_r: VecDeque<f32>,
    frame_in: [f32; DenoiseState::FRAME_SIZE],
    frame_out: [f32; DenoiseState::FRAME_SIZE],
    pub last_vad: f32,
}

impl RnnoiseProcessor {
    pub fn new() -> Self {
        let mut out_l = VecDeque::with_capacity(DenoiseState::FRAME_SIZE * 2);
        let mut out_r = VecDeque::with_capacity(DenoiseState::FRAME_SIZE * 2);
        // Pre-fill 1 frame (10ms) of silence so output FIFO never underruns
        for _ in 0..DenoiseState::FRAME_SIZE {
            out_l.push_back(0.0);
            out_r.push_back(0.0);
        }
        Self {
            state_l: DenoiseState::new(),
            state_r: DenoiseState::new(),
            in_l: VecDeque::with_capacity(DenoiseState::FRAME_SIZE * 2),
            in_r: VecDeque::with_capacity(DenoiseState::FRAME_SIZE * 2),
            out_l,
            out_r,
            frame_in: [0.0; DenoiseState::FRAME_SIZE],
            frame_out: [0.0; DenoiseState::FRAME_SIZE],
            last_vad: 0.0,
        }
    }

    pub fn process_block(&mut self, buf_l: &mut [f32], buf_r: &mut [f32], mono: bool, mix: f32) -> f32 {
        let wet = mix.clamp(0.0, 1.0);
        let dry = 1.0 - wet;
        const SCALE: f32 = 32768.0;
        const INV_SCALE: f32 = 1.0 / 32768.0;

        for i in 0..buf_l.len() {
            let orig_l = buf_l[i];
            let orig_r = buf_r[i];

            self.in_l.push_back(orig_l * SCALE);
            if !mono {
                self.in_r.push_back(orig_r * SCALE);
            }

            if self.in_l.len() >= DenoiseState::FRAME_SIZE {
                for k in 0..DenoiseState::FRAME_SIZE {
                    self.frame_in[k] = self.in_l.pop_front().unwrap_or(0.0);
                }
                let vad = self.state_l.process_frame(&mut self.frame_out, &self.frame_in);
                self.last_vad = self.last_vad * 0.6 + vad * 0.4;
                for k in 0..DenoiseState::FRAME_SIZE {
                    let s = self.frame_out[k] * INV_SCALE;
                    self.out_l.push_back(s);
                    if mono {
                        self.out_r.push_back(s);
                    }
                }
            }

            if !mono && self.in_r.len() >= DenoiseState::FRAME_SIZE {
                for k in 0..DenoiseState::FRAME_SIZE {
                    self.frame_in[k] = self.in_r.pop_front().unwrap_or(0.0);
                }
                let _ = self.state_r.process_frame(&mut self.frame_out, &self.frame_in);
                for k in 0..DenoiseState::FRAME_SIZE {
                    self.out_r.push_back(self.frame_out[k] * INV_SCALE);
                }
            }

            let proc_l = self.out_l.pop_front().unwrap_or(orig_l);
            let proc_r = if mono { proc_l } else { self.out_r.pop_front().unwrap_or(orig_r) };

            buf_l[i] = orig_l * dry + proc_l * wet;
            buf_r[i] = orig_r * dry + proc_r * wet;
        }
        self.last_vad
    }
}

/// Complete real-time channel strip DSP processor
pub struct StripDsp {
    fs: f32,
    hpf: StereoBiquad,
    eq_low: StereoBiquad,
    eq_mid: StereoBiquad,
    eq_high: StereoBiquad,
    denoise_lpf: StereoBiquad,
    deess_bp: StereoBiquad,
    warmth_lp: StereoBiquad,
    warmth_hp: StereoBiquad,
    rnnoise: Option<RnnoiseProcessor>,
    last_hpf: f32,
    last_low: f32,
    last_mid: f32,
    last_high: f32,
    gate_env: f32,
    gate_gain: f32,
    deess_env: f32,
    deess_gain: f32,
    comp_env: f32,
    mod_phase: f32,
    smooth_gain: f32,
    pub last_gr_db: f32,
    pub last_vad: f32,
}

impl StripDsp {
    pub fn new(fs: f32, enable_rnnoise_alloc: bool) -> Self {
        let mut deess_bp = StereoBiquad::bypass();
        deess_bp.set_bandpass(fs, 6500.0, 1.5);
        let mut warmth_lp = StereoBiquad::bypass();
        warmth_lp.set_lowpass(fs, 260.0, 0.707);
        let mut warmth_hp = StereoBiquad::bypass();
        warmth_hp.set_highpass(fs, 4200.0, 0.707);
        Self {
            fs,
            hpf: StereoBiquad::bypass(),
            eq_low: StereoBiquad::bypass(),
            eq_mid: StereoBiquad::bypass(),
            eq_high: StereoBiquad::bypass(),
            denoise_lpf: StereoBiquad::bypass(),
            deess_bp,
            warmth_lp,
            warmth_hp,
            rnnoise: if enable_rnnoise_alloc { Some(RnnoiseProcessor::new()) } else { None },
            last_hpf: -1.0,
            last_low: 999.0,
            last_mid: 999.0,
            last_high: 999.0,
            gate_env: 0.0,
            gate_gain: 1.0,
            deess_env: 0.0,
            deess_gain: 1.0,
            comp_env: 0.0,
            mod_phase: 0.0,
            smooth_gain: 1.0,
            last_gr_db: 0.0,
            last_vad: 0.0,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn process_block(
        &mut self,
        buf_l: &mut [f32],
        buf_r: &mut [f32],
        hpf_hz: f32,
        eq_low_db: f32,
        eq_mid_db: f32,
        eq_high_db: f32,
        pan_x: f32,
        pan_y: f32,
        intellipan_mode: IntellipanMode,
        is_virtual: bool,
        compressor: f32,
        gate: f32,
        denoiser: f32,
        rnnoise_enabled: bool,
        rnnoise_mix: f32,
        deesser: f32,
        warmth: f32,
        bypass_fx: bool,
        gain_db: f32,
        duck_gain_lin: f32,
        limiter_db: f32,
        mono: bool,
        mute_center: bool,
        phase_invert: bool,
        stereo_width: f32,
        muted: bool,
    ) -> (f32, f32) {
        // Stage 0: Neural Network RNNoise AI Noise Suppression (skipped during A/B FX bypass)
        if !bypass_fx && rnnoise_enabled && rnnoise_mix > 0.01 {
            if let Some(rnn) = &mut self.rnnoise {
                self.last_vad = rnn.process_block(buf_l, buf_r, mono, rnnoise_mix);
            }
        } else {
            self.last_vad = 0.0;
        }

        // Compute effective 3-band EQ combining direct sliders + Intellipan Color mode
        let (eff_low, eff_mid, eff_high) = if !is_virtual && intellipan_mode == IntellipanMode::Color {
            // Voicemeeter Intellipan Color mapping:
            // X (-1..1): Left = Bass/Warmth, Right = Treble/Brightness
            // Y (-1..1): Top = Presence/Clarity (+mid/high), Bottom = Mellow (-mid)
            let cx = pan_x.clamp(-1.0, 1.0);
            let cy = pan_y.clamp(-1.0, 1.0);
            (
                (eq_low_db - cx * 6.5 - cy * 2.0).clamp(-15.0, 15.0),
                (eq_mid_db + cy * 5.5).clamp(-15.0, 15.0),
                (eq_high_db + cx * 6.5 + cy * 3.0).clamp(-15.0, 15.0),
            )
        } else {
            (eq_low_db, eq_mid_db, eq_high_db)
        };

        if (hpf_hz - self.last_hpf).abs() > 0.5 {
            self.hpf.set_highpass(self.fs, hpf_hz, 0.707);
            self.last_hpf = hpf_hz;
        }
        if (eff_low - self.last_low).abs() > 0.05 {
            self.eq_low.set_lowshelf(self.fs, 120.0, eff_low);
            self.last_low = eff_low;
        }
        if (eff_mid - self.last_mid).abs() > 0.05 {
            self.eq_mid.set_peaking(self.fs, 1100.0, 1.0, eff_mid);
            self.last_mid = eff_mid;
        }
        if (eff_high - self.last_high).abs() > 0.05 {
            self.eq_high.set_highshelf(self.fs, 6500.0, eff_high);
            self.last_high = eff_high;
        }

        // Gate parameters
        let gate_thresh = if gate > 0.05 {
            db_to_lin(-58.0 + gate * 4.2) // 0..10 -> -58dB .. -16dB
        } else {
            0.0
        };
        let gate_att = (-1.0 / (0.004 * self.fs)).exp();
        let gate_rel = (-1.0 / (0.140 * self.fs)).exp();

        // Compressor parameters (clean auto-makeup without boosting idle noise floor aggressively)
        let comp_active = compressor > 0.05;
        let comp_thresh_db = -6.0 - compressor * 2.8; // 0..10 -> -6dB .. -34dB
        let comp_ratio = 1.0 + compressor * 0.7;      // 1:1 .. 8:1
        let comp_makeup = db_to_lin(compressor * 0.55);
        let comp_att = (-1.0 / (0.008 * self.fs)).exp();
        let comp_rel = (-1.0 / (0.120 * self.fs)).exp();

        // Denoiser dynamic high-cut
        let denoise_active = denoiser > 0.05;
        let denoise_thresh = db_to_lin(-46.0 + denoiser * 2.2);

        // Stereo Balance / Pan (0 dB unity center, no artificial +3 dB boost clipping on hard pan)
        let eff_pan = if is_virtual || intellipan_mode == IntellipanMode::Position {
            pan_x.clamp(-1.0, 1.0)
        } else {
            0.0
        };
        let pan_l = if eff_pan <= 0.0 {
            1.0
        } else {
            (1.0 - eff_pan).sqrt()
        };
        let pan_r = if eff_pan >= 0.0 {
            1.0
        } else {
            (1.0 + eff_pan).sqrt()
        };

        // Modulation FX (Intellipan Modulation mode)
        let mod_active = !is_virtual && intellipan_mode == IntellipanMode::Modulation
            && (pan_x.abs() > 0.06 || pan_y.abs() > 0.06);
        let mod_freq = 2.0 + (pan_x + 1.0) * 65.0; // 2 Hz vibrato .. 132 Hz robot ring-mod
        let mod_depth = ((pan_x * pan_x + pan_y * pan_y).sqrt()).clamp(0.0, 1.0) * 0.85;

        // De-Esser & Warmth/Exciter parameters
        let deess_active = !bypass_fx && deesser > 0.05;
        let deess_thresh = db_to_lin(-18.0 - deesser * 2.2); // 0..10 -> -18dB .. -40dB
        let deess_max_cut = (deesser / 10.0).clamp(0.0, 1.0) * 0.78; // up to ~-13 dB on 6.5 kHz band
        let deess_att = (-1.0 / (0.002 * self.fs)).exp();
        let deess_rel = (-1.0 / (0.040 * self.fs)).exp();

        let warmth_amt = if bypass_fx { 0.0 } else { (warmth / 10.0).clamp(0.0, 1.0) };

        let target_gain = if muted { 0.0 } else { db_to_lin(gain_db) * duck_gain_lin };
        let limit_lin = db_to_lin(limiter_db.min(0.0));
        let phase_sign = if phase_invert { -1.0 } else { 1.0 };

        let mut peak_l = 0.0_f32;
        let mut peak_r = 0.0_f32;
        let mut max_gr_db = 0.0_f32;

        for (sl, sr) in buf_l.iter_mut().zip(buf_r.iter_mut()) {
            let mut l = *sl * phase_sign;
            let mut r = *sr * phase_sign;

            // Karaoke / Mute Center (OOPS vocal removal)
            if !bypass_fx && mute_center {
                let side = (l - r) * 0.707;
                l = side;
                r = -side;
            }

            // Mono sum
            if mono {
                let m = (l + r) * 0.5;
                l = m;
                r = m;
            } else if !bypass_fx && (stereo_width - 1.0).abs() > 0.01 {
                let mid = (l + r) * 0.5;
                let side = (l - r) * 0.5 * stereo_width;
                l = mid + side;
                r = mid - side;
            }

            if !bypass_fx {
                // HPF & 3-band EQ
                let (l1, r1) = self.hpf.process(l, r);
                let (l2, r2) = self.eq_low.process(l1, r1);
                let (l3, r3) = self.eq_mid.process(l2, r2);
                let (l4, r4) = self.eq_high.process(l3, r3);
                l = l4;
                r = r4;

                // Modulation FX
                if mod_active {
                    self.mod_phase += 2.0 * PI * mod_freq / self.fs;
                    if self.mod_phase > 2.0 * PI {
                        self.mod_phase -= 2.0 * PI;
                    }
                    let carrier = self.mod_phase.sin();
                    let dry = 1.0 - mod_depth;
                    l = l * dry + (l * carrier) * mod_depth;
                    r = r * dry + (r * carrier) * mod_depth;
                }

                // Noise Gate
                let level = l.abs().max(r.abs());
                if gate_thresh > 0.0 {
                    if level > self.gate_env {
                        self.gate_env = gate_att * self.gate_env + (1.0 - gate_att) * level;
                    } else {
                        self.gate_env = gate_rel * self.gate_env + (1.0 - gate_rel) * level;
                    }
                    let target_g = if self.gate_env >= gate_thresh {
                        1.0
                    } else {
                        (self.gate_env / gate_thresh).powi(3)
                    };
                    self.gate_gain += (target_g - self.gate_gain) * 0.015;
                    l *= self.gate_gain;
                    r *= self.gate_gain;
                }

                // Denoiser (dynamic expander + gentle hiss attenuation below threshold)
                if denoise_active {
                    let env = l.abs().max(r.abs());
                    if env < denoise_thresh {
                        let atten = (env / denoise_thresh).clamp(0.15, 1.0);
                        self.denoise_lpf.set_lowpass(self.fs, 2200.0 + atten * 11000.0, 0.707);
                        let (dl, dr) = self.denoise_lpf.process(l, r);
                        let mix = (denoiser / 10.0).clamp(0.0, 1.0);
                        l = l * (1.0 - mix) + dl * mix * (0.4 + 0.6 * atten);
                        r = r * (1.0 - mix) + dr * mix * (0.4 + 0.6 * atten);
                    }
                }

                // Split-Band Broadcast De-Esser (smoothly ducks harsh 6.5 kHz sibilance)
                if deess_active {
                    let (sib_l, sib_r) = self.deess_bp.process(l, r);
                    let sib_det = sib_l.abs().max(sib_r.abs());
                    if sib_det > self.deess_env {
                        self.deess_env = deess_att * self.deess_env + (1.0 - deess_att) * sib_det;
                    } else {
                        self.deess_env = deess_rel * self.deess_env + (1.0 - deess_rel) * sib_det;
                    }
                    let target_cut = if self.deess_env > deess_thresh {
                        let excess = ((self.deess_env - deess_thresh) / (self.deess_env + 1e-6)).clamp(0.0, 1.0);
                        (excess * deess_max_cut * 1.4).clamp(0.0, deess_max_cut)
                    } else {
                        0.0
                    };
                    self.deess_gain += ((1.0 - target_cut) - self.deess_gain) * 0.04;
                    let cut = 1.0 - self.deess_gain;
                    l -= sib_l * cut;
                    r -= sib_r * cut;
                }

                // Compressor
                if comp_active {
                    let det = l.abs().max(r.abs());
                    if det > self.comp_env {
                        self.comp_env = comp_att * self.comp_env + (1.0 - comp_att) * det;
                    } else {
                        self.comp_env = comp_rel * self.comp_env + (1.0 - comp_rel) * det;
                    }
                    let env_db = lin_to_db(self.comp_env);
                    if env_db > comp_thresh_db {
                        let over = env_db - comp_thresh_db;
                        let gr_db = over * (1.0 - 1.0 / comp_ratio);
                        let gr_lin = db_to_lin(-gr_db);
                        l *= gr_lin * comp_makeup;
                        r *= gr_lin * comp_makeup;
                        if gr_db > max_gr_db {
                            max_gr_db = gr_db;
                        }
                    } else {
                        l *= comp_makeup;
                        r *= comp_makeup;
                    }
                }

                // Warmth / Broadcast Exciter (tube-style low body + airy harmonic sheen)
                if warmth_amt > 0.005 {
                    let (lo_l, lo_r) = self.warmth_lp.process(l, r);
                    let (hi_l, hi_r) = self.warmth_hp.process(l, r);
                    let body_l = (lo_l * 1.65).tanh() - lo_l;
                    let body_r = (lo_r * 1.65).tanh() - lo_r;
                    let air_l = (hi_l * 2.1).tanh() - hi_l * 0.7;
                    let air_r = (hi_r * 2.1).tanh() - hi_r * 0.7;
                    l += body_l * (warmth_amt * 0.38) + air_l * (warmth_amt * 0.24);
                    r += body_r * (warmth_amt * 0.38) + air_r * (warmth_amt * 0.24);
                    // Gentle unity loudness trim so Warmth doesn't clip
                    let trim = 1.0 / (1.0 + warmth_amt * 0.14);
                    l *= trim;
                    r *= trim;
                }
            }

            // Smooth fader & pan
            self.smooth_gain += (target_gain - self.smooth_gain) * 0.015;
            l *= self.smooth_gain * pan_l;
            r *= self.smooth_gain * pan_r;

            // Soft safety limiter
            if l.abs() > limit_lin {
                l = limit_lin * (l / limit_lin).tanh();
            }
            if r.abs() > limit_lin {
                r = limit_lin * (r / limit_lin).tanh();
            }

            *sl = l;
            *sr = r;

            peak_l = peak_l.max(l.abs());
            peak_r = peak_r.max(r.abs());
        }

        self.last_gr_db = max_gr_db;
        (peak_l, peak_r)
    }
}

/// 15-Band ISO Graphic Equalizer for Output Buses (A1..A5, B1..B3)
pub struct BusEq15 {
    fs: f32,
    filters: [StereoBiquad; 15],
    last_gains: [f32; 15],
}

impl BusEq15 {
    pub fn new(fs: f32) -> Self {
        Self {
            fs,
            filters: std::array::from_fn(|_| StereoBiquad::bypass()),
            last_gains: [0.0; 15],
        }
    }

    pub fn update_if_needed(&mut self, gains: &[f32; 15]) {
        for i in 0..15 {
            if (gains[i] - self.last_gains[i]).abs() > 0.05 {
                let freq = EQ_FREQUENCIES[i];
                if i == 0 {
                    self.filters[i].set_lowshelf(self.fs, freq * 1.4, gains[i]);
                } else if i == 14 {
                    self.filters[i].set_highshelf(self.fs, freq * 0.85, gains[i]);
                } else {
                    self.filters[i].set_peaking(self.fs, freq, 2.2, gains[i]);
                }
                self.last_gains[i] = gains[i];
            }
        }
    }

    pub fn process_block(&mut self, buf_l: &mut [f32], buf_r: &mut [f32], gains: &[f32; 15]) {
        self.update_if_needed(gains);
        for (sl, sr) in buf_l.iter_mut().zip(buf_r.iter_mut()) {
            let mut l = *sl;
            let mut r = *sr;
            for i in 0..15 {
                if self.last_gains[i].abs() > 0.05 {
                    let (nl, nr) = self.filters[i].process(l, r);
                    l = nl;
                    r = nr;
                }
            }
            *sl = l;
            *sr = r;
        }
    }
}

/// Apply Voicemeeter Bus Modes (Normal, MixDown, StereoRepeat, Mono, LeftOnly, RightOnly, Invert, etc.)
pub fn apply_bus_mode(buf_l: &mut [f32], buf_r: &mut [f32], mode: BusMode, mono_btn: bool) {
    for (sl, sr) in buf_l.iter_mut().zip(buf_r.iter_mut()) {
        let mut l = *sl;
        let mut r = *sr;
        match mode {
            BusMode::Normal => {}
            BusMode::MixDownA | BusMode::MixDownB | BusMode::Mono => {
                let m = (l + r) * 0.5;
                l = m;
                r = m;
            }
            BusMode::StereoRepeat => {
                // Keep full stereo, gently reinforce center image
                let m = (l + r) * 0.15;
                l = l * 0.85 + m;
                r = r * 0.85 + m;
            }
            BusMode::Composite => {
                // Sum left + inverted right side detail
                let m = (l + r) * 0.6;
                let s = (l - r) * 0.4;
                l = m + s;
                r = m - s;
            }
            BusMode::UpMix => {
                // Subtle stereo widening
                let m = (l + r) * 0.5;
                let s = (l - r) * 0.65;
                l = m + s;
                r = m - s;
            }
            BusMode::LeftOnly => {
                r = l;
            }
            BusMode::RightOnly => {
                l = r;
            }
            BusMode::Invert => {
                l = -l;
                r = -r;
            }
        }
        if mono_btn {
            let m = (l + r) * 0.5;
            l = m;
            r = m;
        }
        *sl = l;
        *sr = r;
    }
}

// =========================================================================
// FREEVERB STEREO ALGORITHMIC REVERB
// =========================================================================

struct CombFilter {
    buf: Vec<f32>,
    idx: usize,
    filterstore: f32,
}

impl CombFilter {
    fn new(size: usize) -> Self {
        Self { buf: vec![0.0; size.max(1)], idx: 0, filterstore: 0.0 }
    }

    #[inline]
    fn process(&mut self, input: f32, damp1: f32, damp2: f32, feedback: f32) -> f32 {
        let output = self.buf[self.idx];
        self.filterstore = output * damp2 + self.filterstore * damp1;
        if self.filterstore.abs() < 1e-20 { self.filterstore = 0.0; }
        self.buf[self.idx] = input + self.filterstore * feedback;
        self.idx += 1;
        if self.idx >= self.buf.len() { self.idx = 0; }
        output
    }
}

struct AllpassFilter {
    buf: Vec<f32>,
    idx: usize,
}

impl AllpassFilter {
    fn new(size: usize) -> Self {
        Self { buf: vec![0.0; size.max(1)], idx: 0 }
    }

    #[inline]
    fn process(&mut self, input: f32) -> f32 {
        let bufout = self.buf[self.idx];
        let output = -input + bufout;
        self.buf[self.idx] = input + bufout * 0.5;
        self.idx += 1;
        if self.idx >= self.buf.len() { self.idx = 0; }
        output
    }
}

pub struct FreeverbDsp {
    fs: f32,
    combs_l: Vec<CombFilter>,
    combs_r: Vec<CombFilter>,
    allpasses_l: Vec<AllpassFilter>,
    allpasses_r: Vec<AllpassFilter>,
    pre_delay_l: Vec<f32>,
    pre_delay_r: Vec<f32>,
    pre_idx: usize,
}

impl FreeverbDsp {
    pub fn new(fs: f32) -> Self {
        let scale = fs / 44100.0;
        let comb_tunings = [1116, 1188, 1277, 1356, 1422, 1491, 1557, 1617];
        let allpass_tunings = [556, 441, 341, 225];
        let spread = (23.0 * scale) as usize;

        let combs_l = comb_tunings.iter().map(|&t| CombFilter::new((t as f32 * scale) as usize)).collect();
        let combs_r = comb_tunings.iter().map(|&t| CombFilter::new((t as f32 * scale) as usize + spread)).collect();
        let allpasses_l = allpass_tunings.iter().map(|&t| AllpassFilter::new((t as f32 * scale) as usize)).collect();
        let allpasses_r = allpass_tunings.iter().map(|&t| AllpassFilter::new((t as f32 * scale) as usize + spread)).collect();

        let max_pre = (fs * 0.15) as usize;
        Self {
            fs,
            combs_l,
            combs_r,
            allpasses_l,
            allpasses_r,
            pre_delay_l: vec![0.0; max_pre],
            pre_delay_r: vec![0.0; max_pre],
            pre_idx: 0,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn process_block(
        &mut self,
        in_l: &[f32],
        in_r: &[f32],
        out_l: &mut [f32],
        out_r: &mut [f32],
        room_size: f32,
        damping: f32,
        width: f32,
        pre_delay_ms: f32,
        wet_db: f32,
    ) {
        let feedback = (room_size.clamp(0.0, 1.0) * 0.28 + 0.70).min(0.985);
        let damp1 = damping.clamp(0.0, 1.0) * 0.4;
        let damp2 = 1.0 - damp1;
        let wet = db_to_lin(wet_db) * 0.045;
        let wet1 = wet * (width * 0.5 + 0.5);
        let wet2 = wet * ((1.0 - width) * 0.5);
        let pre_len = ((pre_delay_ms.clamp(0.0, 120.0) / 1000.0) * self.fs) as usize;
        let buf_len = self.pre_delay_l.len();

        for i in 0..in_l.len() {
            // Pre-delay write & read
            self.pre_delay_l[self.pre_idx] = in_l[i];
            self.pre_delay_r[self.pre_idx] = in_r[i];
            let read_idx = (self.pre_idx + buf_len - pre_len.min(buf_len - 1)) % buf_len;
            let input = (self.pre_delay_l[read_idx] + self.pre_delay_r[read_idx]) * 0.5;
            self.pre_idx = (self.pre_idx + 1) % buf_len;

            let mut acc_l = 0.0_f32;
            let mut acc_r = 0.0_f32;
            for c in &mut self.combs_l {
                acc_l += c.process(input, damp1, damp2, feedback);
            }
            for c in &mut self.combs_r {
                acc_r += c.process(input, damp1, damp2, feedback);
            }
            for ap in &mut self.allpasses_l {
                acc_l = ap.process(acc_l);
            }
            for ap in &mut self.allpasses_r {
                acc_r = ap.process(acc_r);
            }

            out_l[i] = acc_l * wet1 + acc_r * wet2;
            out_r[i] = acc_r * wet1 + acc_l * wet2;
        }
    }
}

// =========================================================================
// STEREO PING-PONG DELAY
// =========================================================================

pub struct StereoDelayDsp {
    fs: f32,
    buf_l: Vec<f32>,
    buf_r: Vec<f32>,
    write_idx: usize,
    lpf: StereoBiquad,
    last_cut: f32,
}

impl StereoDelayDsp {
    pub fn new(fs: f32) -> Self {
        let max_samples = (fs * 1.6) as usize;
        Self {
            fs,
            buf_l: vec![0.0; max_samples],
            buf_r: vec![0.0; max_samples],
            write_idx: 0,
            lpf: StereoBiquad::bypass(),
            last_cut: -1.0,
        }
    }

    #[allow(clippy::too_many_arguments)]
    pub fn process_block(
        &mut self,
        in_l: &[f32],
        in_r: &[f32],
        out_l: &mut [f32],
        out_r: &mut [f32],
        time_ms: f32,
        feedback: f32,
        high_cut_hz: f32,
        ping_pong: bool,
        wet_db: f32,
    ) {
        if (high_cut_hz - self.last_cut).abs() > 20.0 {
            self.lpf.set_lowpass(self.fs, high_cut_hz, 0.707);
            self.last_cut = high_cut_hz;
        }
        let len = self.buf_l.len();
        let delay_samples = ((time_ms.clamp(20.0, 1400.0) / 1000.0) * self.fs) as usize;
        let delay_samples = delay_samples.clamp(1, len - 2);
        let fb = feedback.clamp(0.0, 0.90);
        let wet = db_to_lin(wet_db);

        for i in 0..in_l.len() {
            let read_idx = (self.write_idx + len - delay_samples) % len;
            let dl = self.buf_l[read_idx];
            let dr = self.buf_r[read_idx];
            let (fl, fr) = self.lpf.process(dl, dr);

            if ping_pong {
                let mono_in = (in_l[i] + in_r[i]) * 0.5;
                self.buf_l[self.write_idx] = mono_in + fr * fb;
                self.buf_r[self.write_idx] = fl * fb;
            } else {
                self.buf_l[self.write_idx] = in_l[i] + fl * fb;
                self.buf_r[self.write_idx] = in_r[i] + fr * fb;
            }

            out_l[i] = fl * wet;
            out_r[i] = fr * wet;
            self.write_idx = (self.write_idx + 1) % len;
        }
    }
}

// =========================================================================
// SIDECHAIN AUTO-DUCKER
// =========================================================================

pub struct AutoDuckerDsp {
    fs: f32,
    env: f32,
    gain_db: f32,
}

impl AutoDuckerDsp {
    pub fn new(fs: f32) -> Self {
        Self { fs, env: 0.0, gain_db: 0.0 }
    }

    pub fn update_block(
        &mut self,
        trigger_l: &[f32],
        trigger_r: &[f32],
        enabled: bool,
        threshold_db: f32,
        duck_depth_db: f32,
        attack_ms: f32,
        release_ms: f32,
    ) -> (f32, f32) {
        if !enabled {
            self.gain_db *= 0.85;
            return (db_to_lin(self.gain_db), self.gain_db.abs());
        }
        let mut rms = 0.0_f32;
        for (l, r) in trigger_l.iter().zip(trigger_r.iter()) {
            let s = l.abs().max(r.abs());
            rms += s * s;
        }
        rms = (rms / trigger_l.len().max(1) as f32).sqrt();
        self.env = self.env * 0.7 + rms * 0.3;

        let block_sec = trigger_l.len() as f32 / self.fs;
        let target_db = if lin_to_db(self.env) > threshold_db {
            duck_depth_db.clamp(-36.0, 0.0)
        } else {
            0.0
        };

        let coeff = if target_db < self.gain_db {
            1.0 - (-block_sec / (attack_ms.max(5.0) / 1000.0)).exp()
        } else {
            1.0 - (-block_sec / (release_ms.max(30.0) / 1000.0)).exp()
        };
        self.gain_db += (target_db - self.gain_db) * coeff;
        (db_to_lin(self.gain_db), self.gain_db.abs())
    }
}

// =========================================================================
// REAL-TIME 48-BAND FFT SPECTRUM ANALYZER + LUFS METER
// =========================================================================

pub struct SpectrumAnalyzer {
    fft_size: usize,
    fs: f32,
    ring: Vec<f32>,
    write_pos: usize,
    window: Vec<f32>,
    fft: std::sync::Arc<dyn rustfft::Fft<f32>>,
    smoothed_bars: Vec<f32>,
    lufs_acc: f32,
}

impl SpectrumAnalyzer {
    pub fn new(fs: f32) -> Self {
        let fft_size = 1024;
        let mut planner = FftPlanner::<f32>::new();
        let fft = planner.plan_fft_forward(fft_size);
        let window: Vec<f32> = (0..fft_size)
            .map(|i| 0.5 * (1.0 - (2.0 * PI * i as f32 / (fft_size - 1) as f32).cos()))
            .collect();
        Self {
            fft_size,
            fs,
            ring: vec![0.0; fft_size],
            write_pos: 0,
            window,
            fft,
            smoothed_bars: vec![0.0; 48],
            lufs_acc: 1e-6,
        }
    }

    pub fn push_block(&mut self, buf_l: &[f32], buf_r: &[f32]) {
        let mut power_sum = 0.0_f32;
        for (&l, &r) in buf_l.iter().zip(buf_r.iter()) {
            let m = (l + r) * 0.5;
            self.ring[self.write_pos] = m;
            self.write_pos = (self.write_pos + 1) % self.fft_size;
            power_sum += 0.5 * (l * l + r * r);
        }
        let block_power = power_sum / buf_l.len().max(1) as f32;
        // ~400ms momentary loudness smoothing
        self.lufs_acc = self.lufs_acc * 0.94 + block_power * 0.06;
    }

    pub fn compute(&mut self) -> (Vec<f32>, f32) {
        let mut buffer: Vec<Complex<f32>> = Vec::with_capacity(self.fft_size);
        for i in 0..self.fft_size {
            let idx = (self.write_pos + i) % self.fft_size;
            buffer.push(Complex::new(self.ring[idx] * self.window[i], 0.0));
        }
        self.fft.process(&mut buffer);

        let num_bars = self.smoothed_bars.len();
        let half = self.fft_size / 2;
        let min_freq = 32.0_f32;
        let max_freq = 18000.0_f32;
        let ratio = (max_freq / min_freq).powf(1.0 / num_bars as f32);

        for b in 0..num_bars {
            let f_lo = min_freq * ratio.powi(b as i32);
            let f_hi = f_lo * ratio;
            let bin_lo = ((f_lo * self.fft_size as f32 / self.fs) as usize).clamp(1, half - 1);
            let bin_hi = ((f_hi * self.fft_size as f32 / self.fs) as usize).clamp(bin_lo, half - 1);

            let mut mag = 0.0_f32;
            for bin in bin_lo..=bin_hi {
                let m = buffer[bin].norm() / (self.fft_size as f32 * 0.25);
                if m > mag {
                    mag = m;
                }
            }
            let db = lin_to_db(mag);
            let norm = ((db + 64.0) / 64.0).clamp(0.0, 1.0);
            // Fast attack, smooth visual decay
            if norm > self.smoothed_bars[b] {
                self.smoothed_bars[b] = self.smoothed_bars[b] * 0.35 + norm * 0.65;
            } else {
                self.smoothed_bars[b] = self.smoothed_bars[b] * 0.82 + norm * 0.18;
            }
        }

        let lufs = (-0.691 + 10.0 * self.lufs_acc.max(1e-7).log10()).clamp(-70.0, 0.0);
        (self.smoothed_bars.clone(), lufs)
    }
}

/// True-Peak Lookahead Brickwall Limiter (64 samples = 1.33 ms @ 48 kHz).
/// Zero heap allocation per block; prevents audible clipping and inter-sample overs.
pub struct LookaheadLimiter {
    delay_l: [f32; 64],
    delay_r: [f32; 64],
    peak_ring: [f32; 64],
    pos: usize,
    prev_l: f32,
    prev_r: f32,
    gain: f32,
    att_coeff: f32,
    rel_coeff: f32,
    pub last_gr_db: f32,
}

impl LookaheadLimiter {
    pub fn new(fs: f32) -> Self {
        Self {
            delay_l: [0.0; 64],
            delay_r: [0.0; 64],
            peak_ring: [0.0; 64],
            pos: 0,
            prev_l: 0.0,
            prev_r: 0.0,
            gain: 1.0,
            // Fast ~0.4 ms attack reaches full attenuation well inside the 1.33 ms lookahead
            att_coeff: (-1.0 / (0.0004 * fs.max(8000.0))).exp(),
            // Smooth 70 ms release prevents pumping
            rel_coeff: (-1.0 / (0.070 * fs.max(8000.0))).exp(),
            last_gr_db: 0.0,
        }
    }

    pub fn process_block(
        &mut self,
        buf_l: &mut [f32],
        buf_r: &mut [f32],
        ceiling_db: f32,
    ) -> (f32, f32, bool) {
        let ceiling = db_to_lin(ceiling_db.clamp(-6.0, -0.1));
        let mut pk_l = 0.0_f32;
        let mut pk_r = 0.0_f32;
        let mut max_gr = 0.0_f32;
        let mut limiting = false;

        for (sl, sr) in buf_l.iter_mut().zip(buf_r.iter_mut()) {
            let in_l = if sl.is_finite() { *sl } else { 0.0 };
            let in_r = if sr.is_finite() { *sr } else { 0.0 };

            // Estimate inter-sample true peak (oversampled midpoint + slope overshoot)
            let mid_l = ((in_l + self.prev_l) * 0.5).abs() + (in_l - self.prev_l).abs() * 0.14;
            let mid_r = ((in_r + self.prev_r) * 0.5).abs() + (in_r - self.prev_r).abs() * 0.14;
            let tp = in_l.abs().max(in_r.abs()).max(mid_l).max(mid_r);
            self.prev_l = in_l;
            self.prev_r = in_r;

            let out_l = self.delay_l[self.pos];
            let out_r = self.delay_r[self.pos];
            self.delay_l[self.pos] = in_l;
            self.delay_r[self.pos] = in_r;
            self.peak_ring[self.pos] = tp;
            self.pos = (self.pos + 1) & 63;

            let mut window_pk = 0.0_f32;
            for &p in &self.peak_ring {
                if p > window_pk {
                    window_pk = p;
                }
            }

            let target_g = if window_pk > ceiling {
                limiting = true;
                (ceiling / window_pk).clamp(0.05, 1.0)
            } else {
                1.0
            };

            if target_g < self.gain {
                self.gain = self.att_coeff * self.gain + (1.0 - self.att_coeff) * target_g;
            } else {
                self.gain = self.rel_coeff * self.gain + (1.0 - self.rel_coeff) * target_g;
            }

            let mut yl = out_l * self.gain;
            let mut yr = out_r * self.gain;
            // Final brickwall safety clamp
            if yl.abs() > ceiling {
                yl = ceiling * (yl / ceiling).tanh();
            }
            if yr.abs() > ceiling {
                yr = ceiling * (yr / ceiling).tanh();
            }

            *sl = yl;
            *sr = yr;
            pk_l = pk_l.max(yl.abs());
            pk_r = pk_r.max(yr.abs());
            if self.gain < 0.999 {
                let gr = -lin_to_db(self.gain);
                if gr > max_gr {
                    max_gr = gr;
                }
            }
        }
        self.last_gr_db = max_gr;
        (pk_l, pk_r, limiting)
    }
}

/// Real-time Audio Sync Delay (0..300 ms) for lip-sync alignment with webcams/OBS.
/// Pre-allocated circular buffer; smooth fractional read pointer avoids clicks while dragging.
pub struct SyncDelayDsp {
    buf_l: Vec<f32>,
    buf_r: Vec<f32>,
    write_pos: usize,
    max_samples: usize,
    fs: f32,
    smooth_samples: f32,
}

impl SyncDelayDsp {
    pub fn new(fs: f32) -> Self {
        let max_samples = ((fs * 0.305) as usize).max(2048);
        Self {
            buf_l: vec![0.0; max_samples],
            buf_r: vec![0.0; max_samples],
            write_pos: 0,
            max_samples,
            fs,
            smooth_samples: 0.0,
        }
    }

    pub fn process_block(&mut self, buf_l: &mut [f32], buf_r: &mut [f32], delay_ms: f32) {
        let target = (delay_ms.clamp(0.0, 300.0) * 0.001 * self.fs).min((self.max_samples - 2) as f32);
        // Zero-cost passthrough when inactive and settled
        if target < 0.5 && self.smooth_samples < 0.5 {
            self.smooth_samples = 0.0;
            return;
        }
        let len = self.max_samples;
        for (sl, sr) in buf_l.iter_mut().zip(buf_r.iter_mut()) {
            self.buf_l[self.write_pos] = *sl;
            self.buf_r[self.write_pos] = *sr;

            self.smooth_samples += (target - self.smooth_samples) * 0.003;
            let d = self.smooth_samples.clamp(0.0, (len - 2) as f32);
            let d_int = d.floor() as usize;
            let frac = d - d_int as f32;

            let idx0 = (self.write_pos + len - d_int) % len;
            let idx1 = (idx0 + len - 1) % len;

            *sl = self.buf_l[idx0] * (1.0 - frac) + self.buf_l[idx1] * frac;
            *sr = self.buf_r[idx0] * (1.0 - frac) + self.buf_r[idx1] * frac;

            self.write_pos = (self.write_pos + 1) % len;
        }
    }
}

/// Automatic 5-second Broadcast Microphone Calibrator (real-time safe, fixed buffers).
#[derive(Debug, Clone, serde::Serialize)]
pub struct MicCalibrationResult {
    pub strip_id: usize,
    pub gain_db: f32,
    pub hpf_hz: f32,
    pub gate: f32,
    pub compressor: f32,
    pub deesser: f32,
    pub warmth: f32,
    pub rnnoise_enabled: bool,
    pub rnnoise_mix: f32,
    pub noise_floor_db: f32,
    pub speech_rms_db: f32,
}

pub struct MicCalibrator {
    pub active_strip: Option<usize>,
    block_rms: [f32; 960],
    block_sib: [f32; 960],
    count: usize,
    target_blocks: usize,
    max_peak: f32,
    sib_bp: StereoBiquad,
}

impl MicCalibrator {
    pub fn new(fs: f32) -> Self {
        let mut sib_bp = StereoBiquad::bypass();
        sib_bp.set_bandpass(fs, 6500.0, 1.5);
        // 5.0 seconds @ 256 samples / 48 kHz ~= 938 blocks
        let target_blocks = ((5.0 * fs / 256.0).round() as usize).clamp(120, 960);
        Self {
            active_strip: None,
            block_rms: [0.0; 960],
            block_sib: [0.0; 960],
            count: 0,
            target_blocks,
            max_peak: 0.0,
            sib_bp,
        }
    }

    pub fn start(&mut self, strip_id: usize) {
        self.active_strip = Some(strip_id);
        self.count = 0;
        self.max_peak = 0.0;
    }

    pub fn progress(&self) -> f32 {
        if self.active_strip.is_some() {
            (self.count as f32 / self.target_blocks as f32).clamp(0.0, 1.0)
        } else {
            0.0
        }
    }

    /// Feed one raw audio block; returns `Some(result)` when the 5s analysis completes.
    pub fn push_block(&mut self, buf_l: &[f32], buf_r: &[f32]) -> Option<MicCalibrationResult> {
        let strip_id = self.active_strip?;
        let n = buf_l.len().min(buf_r.len());
        if n == 0 {
            return None;
        }
        let mut sum_sq = 0.0_f32;
        let mut sib_sq = 0.0_f32;
        for i in 0..n {
            let m = (buf_l[i] + buf_r[i]) * 0.5;
            sum_sq += m * m;
            self.max_peak = self.max_peak.max(m.abs());
            let (sl, _) = self.sib_bp.process(m, 0.0);
            sib_sq += sl * sl;
        }
        let rms = (sum_sq / n as f32).sqrt();
        let sib = (sib_sq / n as f32).sqrt();

        if self.count < self.target_blocks {
            self.block_rms[self.count] = rms;
            self.block_sib[self.count] = sib;
            self.count += 1;
        }

        if self.count >= self.target_blocks {
            self.active_strip = None;
            return Some(self.finalize(strip_id));
        }
        None
    }

    fn finalize(&self, strip_id: usize) -> MicCalibrationResult {
        let n = self.count.max(1);
        let mut sorted = [0.0_f32; 960];
        sorted[..n].copy_from_slice(&self.block_rms[..n]);
        sorted[..n].sort_by(|a, b| a.partial_cmp(b).unwrap_or(std::cmp::Ordering::Equal));

        let floor_rms = sorted[n / 5].max(1e-5); // 20th percentile = ambient noise floor
        let speech_rms = sorted[(n * 85) / 100].max(floor_rms * 1.2); // 85th percentile = voice
        let noise_floor_db = lin_to_db(floor_rms);
        let speech_rms_db = lin_to_db(speech_rms);

        // Compute average sibilance ratio on active speech blocks
        let active_thresh = speech_rms * 0.45;
        let mut sib_ratio_sum = 0.0_f32;
        let mut sib_cnt = 0usize;
        for i in 0..n {
            if self.block_rms[i] >= active_thresh && self.block_rms[i] > 1e-4 {
                sib_ratio_sum += self.block_sib[i] / self.block_rms[i];
                sib_cnt += 1;
            }
        }
        let avg_sib = if sib_cnt > 0 { sib_ratio_sum / sib_cnt as f32 } else { 0.12 };

        // Target broadcast speech RMS = -18 dBFS, preserving headroom against peaks
        let desired_gain = if speech_rms_db > -55.0 {
            (-18.0 - speech_rms_db).clamp(-10.0, 16.0)
        } else {
            0.0 // mic was silent; don't crank gain wildly
        };
        let peak_db = lin_to_db(self.max_peak.max(1e-5));
        let safe_gain = desired_gain.min((-3.0 - peak_db).max(-10.0)).clamp(-10.0, 16.0);

        // Gate placed ~6 dB above post-gain noise floor (mapped onto 0..10 scale where -58 + g*4.2)
        let post_floor_db = noise_floor_db + safe_gain;
        let gate_target_db = (post_floor_db + 6.0).clamp(-54.0, -30.0);
        let gate = ((gate_target_db + 58.0) / 4.2).clamp(1.2, 4.5);

        // Enable RNNoise when ambient room noise is audible
        let rnnoise_enabled = noise_floor_db > -56.0;
        let rnnoise_mix = if noise_floor_db > -44.0 { 1.0 } else { 0.85 };

        // Dynamic range -> smooth vocal compression (2.6..4.5)
        let crest = (peak_db - speech_rms_db).clamp(6.0, 22.0);
        let compressor = (2.4 + ((crest - 8.0) / 14.0) * 2.0).clamp(2.5, 4.6);

        // Sibilance ratio -> De-Esser (2.0..5.5)
        let deesser = (1.5 + avg_sib * 14.0).clamp(2.0, 5.5);

        MicCalibrationResult {
            strip_id,
            gain_db: (safe_gain * 2.0).round() / 2.0,
            hpf_hz: 85.0,
            gate: (gate * 10.0).round() / 10.0,
            compressor: (compressor * 10.0).round() / 10.0,
            deesser: (deesser * 10.0).round() / 10.0,
            warmth: 2.5,
            rnnoise_enabled,
            rnnoise_mix,
            noise_floor_db,
            speech_rms_db,
        }
    }
}

/// Real-Time Master Spatial & Psychoacoustic Enhancer:
/// 1. Bass Enhancer (MaxxBass/TruBass-style harmonic sub-bass generator + sub shelf)
/// 2. SRS WOW HD (Frequency-selective 3D stereo widening + FOCUS/Definition clarity)
/// 3. Spatial 3D / Atmos Virtualizer (HRTF ITD crossfeed + height/surround early reflections)
/// 4. Virtual 7.1 Surround Binaural Array (FL/FR/C/LFE/SL/SR/RL/RR HRTF for IEMs/Headphones)
/// Zero heap allocations per block; fixed power-of-two delay buffers.
pub struct SpatialEnhancerDsp {
    fs: f32,
    // Bass Enhancer filters
    bass_sub_lp: StereoBiquad,
    bass_harm_bp: StereoBiquad,
    bass_shelf: StereoBiquad,
    last_bass: f32,
    // SRS WOW HD filters
    srs_low_lp: StereoBiquad,
    srs_focus: StereoBiquad,
    srs_air: StereoBiquad,
    last_srs: f32,
    // Atmos 3D Virtualizer filters & fixed early-reflection delay ring
    atmos_cross_lp: StereoBiquad,
    atmos_refl_lp: StereoBiquad,
    atmos_tone: StereoBiquad,
    atmos_sub: StereoBiquad,
    last_atmos_mode: AtmosMode,
    last_atmos_depth: f32,
    ring_l: [f32; 1024],
    ring_r: [f32; 1024],
    ring_pos: usize,
    // Virtual 7.1 Binaural Speaker Array (FL/FR ±30°, C 0°, LFE, SL/SR ±90°, RL/RR ±135°)
    v71_lfe_lp: StereoBiquad,
    v71_front_xf_lp: StereoBiquad,
    v71_side_xf_lp: StereoBiquad,
    v71_rear_pinna_lp: StereoBiquad,
    v71_ring_fl: [f32; 2048],
    v71_ring_fr: [f32; 2048],
    v71_ring_sl: [f32; 2048],
    v71_ring_sr: [f32; 2048],
    v71_pos: usize,
}

impl SpatialEnhancerDsp {
    pub fn new(fs: f32) -> Self {
        let mut bass_sub_lp = StereoBiquad::bypass();
        bass_sub_lp.set_lowpass(fs, 105.0, 0.707);

        let mut bass_harm_bp = StereoBiquad::bypass();
        bass_harm_bp.set_bandpass(fs, 145.0, 0.85);

        let mut srs_low_lp = StereoBiquad::bypass();
        srs_low_lp.set_lowpass(fs, 140.0, 0.707);

        let mut atmos_cross_lp = StereoBiquad::bypass();
        atmos_cross_lp.set_lowpass(fs, 3200.0, 0.707);

        let mut atmos_refl_lp = StereoBiquad::bypass();
        atmos_refl_lp.set_lowpass(fs, 4800.0, 0.707);

        let mut v71_lfe_lp = StereoBiquad::bypass();
        v71_lfe_lp.set_lowpass(fs, 90.0, 0.707);

        let mut v71_front_xf_lp = StereoBiquad::bypass();
        v71_front_xf_lp.set_lowpass(fs, 4200.0, 0.707);

        let mut v71_side_xf_lp = StereoBiquad::bypass();
        v71_side_xf_lp.set_lowpass(fs, 1800.0, 0.707);

        let mut v71_rear_pinna_lp = StereoBiquad::bypass();
        v71_rear_pinna_lp.set_lowpass(fs, 2600.0, 0.707);

        Self {
            fs,
            bass_sub_lp,
            bass_harm_bp,
            bass_shelf: StereoBiquad::bypass(),
            last_bass: -1.0,
            srs_low_lp,
            srs_focus: StereoBiquad::bypass(),
            srs_air: StereoBiquad::bypass(),
            last_srs: -1.0,
            atmos_cross_lp,
            atmos_refl_lp,
            atmos_tone: StereoBiquad::bypass(),
            atmos_sub: StereoBiquad::bypass(),
            last_atmos_mode: AtmosMode::Off,
            last_atmos_depth: -1.0,
            ring_l: [0.0; 1024],
            ring_r: [0.0; 1024],
            ring_pos: 0,
            v71_lfe_lp,
            v71_front_xf_lp,
            v71_side_xf_lp,
            v71_rear_pinna_lp,
            v71_ring_fl: [0.0; 2048],
            v71_ring_fr: [0.0; 2048],
            v71_ring_sl: [0.0; 2048],
            v71_ring_sr: [0.0; 2048],
            v71_pos: 0,
        }
    }

    pub fn process_block(
        &mut self,
        buf_l: &mut [f32],
        buf_r: &mut [f32],
        bass_enhancer: f32,
        srs_wow: f32,
        atmos_mode: AtmosMode,
        atmos_depth: f32,
        surround_71_enabled: bool,
        surround_71_room: f32,
    ) {
        let bass_amt = (bass_enhancer / 10.0).clamp(0.0, 1.0);
        let srs_amt = (srs_wow / 10.0).clamp(0.0, 1.0);
        let atmos_amt = if atmos_mode == AtmosMode::Off {
            0.0
        } else {
            (atmos_depth / 10.0).clamp(0.0, 1.0)
        };
        let v71_amt = if surround_71_enabled {
            (surround_71_room / 10.0).clamp(0.1, 1.0)
        } else {
            0.0
        };

        // Zero-cost passthrough when all spatial/bass enhancers are off
        if bass_amt < 0.005 && srs_amt < 0.005 && atmos_amt < 0.005 && !surround_71_enabled {
            return;
        }

        // Update filter coefficients only when user parameters change
        if (bass_amt - self.last_bass).abs() > 0.01 {
            if bass_amt < 0.005 {
                self.bass_shelf.set_bypass();
            } else {
                self.bass_shelf.set_lowshelf(self.fs, 68.0, bass_amt * 4.2);
            }
            self.last_bass = bass_amt;
        }

        if (srs_amt - self.last_srs).abs() > 0.01 {
            if srs_amt < 0.005 {
                self.srs_focus.set_bypass();
                self.srs_air.set_bypass();
            } else {
                self.srs_focus.set_peaking(self.fs, 2800.0, 1.1, srs_amt * 2.8);
                self.srs_air.set_highshelf(self.fs, 9000.0, srs_amt * 3.2);
            }
            self.last_srs = srs_amt;
        }

        if atmos_mode != self.last_atmos_mode || (atmos_amt - self.last_atmos_depth).abs() > 0.01 {
            match atmos_mode {
                AtmosMode::Off => {
                    self.atmos_tone.set_bypass();
                    self.atmos_sub.set_bypass();
                }
                AtmosMode::Movie => {
                    self.atmos_tone.set_peaking(self.fs, 2200.0, 1.0, atmos_amt * 1.8);
                    self.atmos_sub.set_lowshelf(self.fs, 65.0, atmos_amt * 2.4);
                }
                AtmosMode::Music => {
                    self.atmos_tone.set_highshelf(self.fs, 8500.0, atmos_amt * 1.5);
                    self.atmos_sub.set_lowshelf(self.fs, 75.0, atmos_amt * 1.2);
                }
                AtmosMode::Gaming => {
                    self.atmos_tone.set_peaking(self.fs, 3600.0, 1.2, atmos_amt * 2.4);
                    self.atmos_sub.set_lowshelf(self.fs, 85.0, -atmos_amt * 1.2);
                }
                AtmosMode::Voice => {
                    self.atmos_tone.set_peaking(self.fs, 2500.0, 1.1, atmos_amt * 2.2);
                    self.atmos_sub.set_highpass(self.fs, 70.0, 0.707);
                }
            }
            self.last_atmos_mode = atmos_mode;
            self.last_atmos_depth = atmos_amt;
        }

        // Atmos spatial geometry per mode
        let (atmos_width, refl_mix, cross_mix, tap_a, tap_b, tap_h) = match atmos_mode {
            AtmosMode::Off => (1.0, 0.0, 0.0, 14usize, 337usize, 541usize),
            AtmosMode::Movie => (1.0 + 0.42 * atmos_amt, 0.22 * atmos_amt, 0.14 * atmos_amt, 14, 383, 683),
            AtmosMode::Music => (1.0 + 0.30 * atmos_amt, 0.15 * atmos_amt, 0.12 * atmos_amt, 13, 337, 541),
            AtmosMode::Gaming => (1.0 + 0.50 * atmos_amt, 0.10 * atmos_amt, 0.08 * atmos_amt, 11, 211, 353),
            AtmosMode::Voice => (1.0 + 0.10 * atmos_amt, 0.08 * atmos_amt, 0.16 * atmos_amt, 12, 263, 419),
        };

        // Gentle loudness trim so stacking Bass + SRS + Atmos + 7.1 doesn't slam the limiter
        let auto_trim =
            1.0 / (1.0 + bass_amt * 0.16 + srs_amt * 0.12 + atmos_amt * 0.10 + v71_amt * 0.14);

        // Pre-compute Virtual 7.1 room reflection taps scaled by room size (0.1..1.0)
        let rear_tap_l = (360.0 + v71_amt * 340.0) as usize; // ~7.5..14.6 ms
        let rear_tap_r = (430.0 + v71_amt * 380.0) as usize; // ~9.0..16.9 ms
        let room_tap_l = (620.0 + v71_amt * 620.0) as usize; // ~12.9..25.8 ms
        let room_tap_r = (710.0 + v71_amt * 680.0) as usize; // ~14.8..29.0 ms

        for (sl, sr) in buf_l.iter_mut().zip(buf_r.iter_mut()) {
            let mut l = if sl.is_finite() { *sl } else { 0.0 };
            let mut r = if sr.is_finite() { *sr } else { 0.0 };

            // 1. Psychoacoustic Bass Enhancer (Missing-Fundamental harmonics + tight sub shelf)
            if bass_amt >= 0.005 {
                let (sub_l, sub_r) = self.bass_sub_lp.process(l, r);
                let sub_m = (sub_l + sub_r) * 0.5;
                // Generate warm 2nd/3rd harmonics from sub-bass
                let sat = (sub_m * (1.8 + bass_amt * 1.4)).tanh() - sub_m * 0.35;
                let (h_m, _) = self.bass_harm_bp.process(sat, 0.0);
                let (sh_l, sh_r) = self.bass_shelf.process(l, r);
                l = sh_l + h_m * (bass_amt * 0.36);
                r = sh_r + h_m * (bass_amt * 0.36);
            }

            // 2. SRS WOW HD (Frequency-selective 3D Stereo Expansion + FOCUS / Definition)
            if srs_amt >= 0.005 {
                let (lo_l, lo_r) = self.srs_low_lp.process(l, r);
                let hi_l = l - lo_l;
                let hi_r = r - lo_r;
                // Keep sub-bass tight & centered; expand upper stereo soundstage
                let lo_m = (lo_l + lo_r) * 0.5;
                let lo_s = (lo_l - lo_r) * 0.5 * (1.0 - srs_amt * 0.45);
                let hi_m = (hi_l + hi_r) * 0.5;
                let hi_s = (hi_l - hi_r) * 0.5 * (1.0 + srs_amt * 0.72);
                let wl = (lo_m + lo_s) + (hi_m + hi_s);
                let wr = (lo_m - lo_s) + (hi_m - hi_s);
                let (fl, fr) = self.srs_focus.process(wl, wr);
                let (al, ar) = self.srs_air.process(fl, fr);
                l = al;
                r = ar;
            }

            // 3. Spatial 3D / Atmos Virtualizer (HRTF ITD crossfeed + surround/height reflections)
            if atmos_amt >= 0.005 {
                let (t_l, t_r) = self.atmos_tone.process(l, r);
                let (s_l, s_r) = self.atmos_sub.process(t_l, t_r);

                self.ring_l[self.ring_pos] = s_l;
                self.ring_r[self.ring_pos] = s_r;

                let itd_l = self.ring_l[(self.ring_pos + 1024 - tap_a) & 1023];
                let itd_r = self.ring_r[(self.ring_pos + 1024 - tap_a) & 1023];
                let (xf_l, xf_r) = self.atmos_cross_lp.process(itd_l, itd_r);

                // Early asymmetrical surround & height reflections
                let e_l = self.ring_r[(self.ring_pos + 1024 - tap_b) & 1023] * 0.65
                    - self.ring_l[(self.ring_pos + 1024 - tap_h) & 1023] * 0.45;
                let e_r = self.ring_l[(self.ring_pos + 1024 - tap_b) & 1023] * 0.65
                    - self.ring_r[(self.ring_pos + 1024 - tap_h) & 1023] * 0.45;
                let (rf_l, rf_r) = self.atmos_refl_lp.process(e_l, e_r);

                // Spatial M/S expansion + binaural crossfeed + height/surround halo
                let m = (s_l + s_r) * 0.5;
                let side = (s_l - s_r) * 0.5 * atmos_width;
                l = (m + side) + xf_r * cross_mix + rf_l * refl_mix;
                r = (m - side) + xf_l * cross_mix + rf_r * refl_mix;

                self.ring_pos = (self.ring_pos + 1) & 1023;
            }

            // 4. Virtual 7.1 Surround Binaural Array (FL, FR, C, LFE, SL, SR, RL, RR)
            // Tuned for out-of-head localization on IEMs (KZ EDX Pro) & stereo headphones
            if surround_71_enabled {
                // Separate LFE (.1 sub-bass < 90 Hz) so low-end stays tight and centered
                let (lfe_l, lfe_r) = self.v71_lfe_lp.process(l, r);
                let lfe = (lfe_l + lfe_r) * 0.5;
                let hi_l = l - lfe_l;
                let hi_r = r - lfe_r;

                // Dolby Pro Logic IIx-style 7.1 channel matrix decomposition
                let center = (hi_l + hi_r) * 0.5;
                let side_diff = (hi_l - hi_r) * 0.5;
                let fl = hi_l - center * 0.35;
                let fr = hi_r - center * 0.35;
                let sl_ch = side_diff * (0.85 + 0.45 * v71_amt);
                let sr_ch = -side_diff * (0.85 + 0.45 * v71_amt);

                self.v71_ring_fl[self.v71_pos] = fl;
                self.v71_ring_fr[self.v71_pos] = fr;
                self.v71_ring_sl[self.v71_pos] = sl_ch;
                self.v71_ring_sr[self.v71_pos] = sr_ch;

                // HRTF ITD cross-ear delays: Front ±30° (12 samples = 0.25 ms), Side ±90° (31 samples = 0.65 ms)
                let fl_xf = self.v71_ring_fl[(self.v71_pos + 2048 - 12) & 2047];
                let fr_xf = self.v71_ring_fr[(self.v71_pos + 2048 - 12) & 2047];
                let (fl_sh, fr_sh) = self.v71_front_xf_lp.process(fl_xf, fr_xf);

                let sl_xf = self.v71_ring_sl[(self.v71_pos + 2048 - 31) & 2047];
                let sr_xf = self.v71_ring_sr[(self.v71_pos + 2048 - 31) & 2047];
                let (sl_sh, sr_sh) = self.v71_side_xf_lp.process(sl_xf, sr_xf);

                // Rear Surround RL / RR (±135°) with pinna rear-shadow HF damping + virtual room reflections
                let rl_raw = self.v71_ring_sl[(self.v71_pos + 2048 - rear_tap_l) & 2047] * 0.62
                    + self.v71_ring_fr[(self.v71_pos + 2048 - room_tap_l) & 2047] * 0.24;
                let rr_raw = self.v71_ring_sr[(self.v71_pos + 2048 - rear_tap_r) & 2047] * 0.62
                    + self.v71_ring_fl[(self.v71_pos + 2048 - room_tap_r) & 2047] * 0.24;
                let (rl, rr) = self.v71_rear_pinna_lp.process(rl_raw, rr_raw);

                // Binaural sum at Left & Right eardrums (direct + ITD head-shadow crossfeed + rear/room + C + LFE)
                let rear_gain = 0.28 + 0.34 * v71_amt;
                let ear_l = lfe * 1.06
                    + center * 0.56
                    + fl * 0.78
                    + fr_sh * 0.22
                    + sl_ch * 0.52
                    + sr_sh * 0.14
                    + (rl * 0.80 + rr * 0.20) * rear_gain;
                let ear_r = lfe * 1.06
                    + center * 0.56
                    + fr * 0.78
                    + fl_sh * 0.22
                    + sr_ch * 0.52
                    + sl_sh * 0.14
                    + (rr * 0.80 + rl * 0.20) * rear_gain;

                l = ear_l;
                r = ear_r;
                self.v71_pos = (self.v71_pos + 1) & 2047;
            }

            l *= auto_trim;
            r *= auto_trim;
            *sl = if l.is_finite() { l } else { 0.0 };
            *sr = if r.is_finite() { r } else { 0.0 };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lookahead_limiter_prevents_overshoots() {
        let fs = 48_000.0;
        let mut lim = LookaheadLimiter::new(fs);
        let ceiling_db = -1.0;
        let ceiling = db_to_lin(ceiling_db);

        let mut l = vec![0.0_f32; 256];
        let mut r = vec![0.0_f32; 256];
        for i in 0..256 {
            l[i] = 2.5 * (2.0 * PI * 1000.0 * i as f32 / fs).sin();
            r[i] = l[i];
        }
        let (pk_l, pk_r, limiting) = lim.process_block(&mut l, &mut r, ceiling_db);
        assert!(limiting);
        assert!(pk_l <= ceiling + 0.02, "peak exceeded ceiling: {}", pk_l);
        assert!(pk_r <= ceiling + 0.02);
        assert!(l.iter().all(|v| v.is_finite()));
    }

    #[test]
    fn sync_delay_shifts_impulse_accurately() {
        let fs = 48_000.0;
        let mut del = SyncDelayDsp::new(fs);
        // Settle delay to 10 ms (480 samples)
        for _ in 0..40 {
            let mut z1 = vec![0.0_f32; 256];
            let mut z2 = vec![0.0_f32; 256];
            del.process_block(&mut z1, &mut z2, 10.0);
        }
        let mut l = vec![0.0_f32; 1024];
        let mut r = vec![0.0_f32; 1024];
        l[0] = 1.0;
        r[0] = 1.0;
        del.process_block(&mut l, &mut r, 10.0);
        let (peak_idx, &peak_val) = l
            .iter()
            .enumerate()
            .max_by(|a, b| a.1.abs().partial_cmp(&b.1.abs()).unwrap())
            .unwrap();
        assert!(peak_val > 0.7, "delayed impulse lost: {}", peak_val);
        assert!((peak_idx as i32 - 480).abs() <= 4, "impulse at {}", peak_idx);
    }

    #[test]
    fn mic_calibrator_produces_sane_broadcast_settings() {
        let fs = 48_000.0;
        let mut cal = MicCalibrator::new(fs);
        cal.start(0);
        let mut result = None;
        for b in 0..1000 {
            // Simulate quiet room (first 25%) + normal voice at ~-24 dBFS (75%)
            let amp = if b % 4 == 0 { 0.004 } else { 0.08 };
            let sig: Vec<f32> = (0..256)
                .map(|i| amp * (2.0 * PI * 320.0 * (b * 256 + i) as f32 / fs).sin())
                .collect();
            if let Some(res) = cal.push_block(&sig, &sig) {
                result = Some(res);
                break;
            }
        }
        let res = result.expect("calibration should finish within 5s");
        assert!(res.gain_db.is_finite() && res.gain_db >= -10.0 && res.gain_db <= 16.0);
        assert_eq!(res.hpf_hz, 85.0);
        assert!(res.compressor >= 2.0 && res.deesser >= 1.5);
    }

    #[test]
    fn spatial_enhancer_transparent_when_off_and_finite_when_maxed() {
        let fs = 48_000.0;
        let mut sp = SpatialEnhancerDsp::new(fs);
        let orig_l: Vec<f32> = (0..256)
            .map(|i| 0.3 * (2.0 * PI * 75.0 * i as f32 / fs).sin())
            .collect();
        let orig_r: Vec<f32> = (0..256)
            .map(|i| 0.25 * (2.0 * PI * 440.0 * i as f32 / fs).sin())
            .collect();

        // Off -> bit-exact passthrough
        let mut l = orig_l.clone();
        let mut r = orig_r.clone();
        sp.process_block(&mut l, &mut r, 0.0, 0.0, AtmosMode::Off, 0.0, false, 5.5);
        assert_eq!(l, orig_l);
        assert_eq!(r, orig_r);

        // Max Bass Enhancer + SRS WOW + Atmos Movie + Virtual 7.1 across 20 consecutive blocks
        for _ in 0..20 {
            let mut bl = orig_l.clone();
            let mut br = orig_r.clone();
            sp.process_block(&mut bl, &mut br, 10.0, 10.0, AtmosMode::Movie, 10.0, true, 8.0);
            assert!(bl.iter().all(|v| v.is_finite() && v.abs() < 2.5));
            assert!(br.iter().all(|v| v.is_finite() && v.abs() < 2.5));
        }
    }
}
