use std::collections::VecDeque;
use std::f32::consts::PI;
use nnnoiseless::DenoiseState;
use rustfft::{FftPlanner, num_complex::Complex};
use crate::state::{BusMode, EQ_FREQUENCIES, IntellipanMode};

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
    rnnoise: Option<RnnoiseProcessor>,
    last_hpf: f32,
    last_low: f32,
    last_mid: f32,
    last_high: f32,
    gate_env: f32,
    gate_gain: f32,
    comp_env: f32,
    mod_phase: f32,
    smooth_gain: f32,
    pub last_gr_db: f32,
    pub last_vad: f32,
}

impl StripDsp {
    pub fn new(fs: f32, enable_rnnoise_alloc: bool) -> Self {
        Self {
            fs,
            hpf: StereoBiquad::bypass(),
            eq_low: StereoBiquad::bypass(),
            eq_mid: StereoBiquad::bypass(),
            eq_high: StereoBiquad::bypass(),
            denoise_lpf: StereoBiquad::bypass(),
            rnnoise: if enable_rnnoise_alloc { Some(RnnoiseProcessor::new()) } else { None },
            last_hpf: -1.0,
            last_low: 999.0,
            last_mid: 999.0,
            last_high: 999.0,
            gate_env: 0.0,
            gate_gain: 1.0,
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
        gain_db: f32,
        duck_gain_lin: f32,
        limiter_db: f32,
        mono: bool,
        mute_center: bool,
        phase_invert: bool,
        stereo_width: f32,
        muted: bool,
    ) -> (f32, f32) {
        // Stage 0: Neural Network RNNoise AI Noise Suppression (pre-dynamics & EQ for cleanest voice!)
        if rnnoise_enabled && rnnoise_mix > 0.01 {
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
            if mute_center {
                let side = (l - r) * 0.707;
                l = side;
                r = -side;
            }

            // Mono sum
            if mono {
                let m = (l + r) * 0.5;
                l = m;
                r = m;
            } else if (stereo_width - 1.0).abs() > 0.01 {
                let mid = (l + r) * 0.5;
                let side = (l - r) * 0.5 * stereo_width;
                l = mid + side;
                r = mid - side;
            }

            // HPF & 3-band EQ
            let (l1, r1) = self.hpf.process(l, r);
            let (l2, r2) = self.eq_low.process(l1, r1);
            let (l3, r3) = self.eq_mid.process(l2, r2);
            let (mut l, mut r) = self.eq_high.process(l3, r3);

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
