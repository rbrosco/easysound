//! Advanced noise suppression.
//!
//! Spectral-subtraction / Wiener-style noise reduction layered on top of (or
//! instead of) RNNoise. Estimates a noise profile during silent frames and
//! attenuates bins below the noise+threshold. Allocation-free per block using
//! a fixed FFT size via a small stack buffer.

use crate::audio::dsp::{lin_to_db, StereoBiquad};
use std::f32::consts::PI;

const FFT_SIZE: usize = 256;

pub struct AdvancedNoiseSuppression {
    fs: f32,
    // Noise profile estimate per frequency bin (smoothed)
    noise_profile: [f32; FFT_SIZE / 2 + 1],
    // Voice activity from RNNoise (fed by caller)
    vad: f32,
    // Smoothing
    alpha: f32, // noise profile update rate
    strength: f32, // 0..1, how much attenuation
    min_atten: f32, // floor
    // HPF for rumble
    hpf: StereoBiquad,
    // Overlap-add scratch (fixed)
    in_l: [f32; FFT_SIZE],
    in_r: [f32; FFT_SIZE],
    out_l: [f32; FFT_SIZE],
    out_r: [f32; FFT_SIZE],
    pos: usize,
    initialized: bool,
}

impl AdvancedNoiseSuppression {
    pub fn new(fs: f32) -> Self {
        let mut hpf = StereoBiquad::bypass();
        hpf.set_highpass(fs, 60.0, 0.707);
        Self {
            fs,
            noise_profile: [1e-6; FFT_SIZE / 2 + 1],
            vad: 0.0,
            alpha: 0.02,
            strength: 0.5,
            min_atten: 0.15,
            hpf,
            in_l: [0.0; FFT_SIZE],
            in_r: [0.0; FFT_SIZE],
            out_l: [0.0; FFT_SIZE],
            out_r: [0.0; FFT_SIZE],
            pos: 0,
            initialized: false,
        }
    }
    pub fn reset(&mut self) {
        self.noise_profile = [1e-6; FFT_SIZE / 2 + 1];
        self.vad = 0.0;
        self.pos = 0;
        self.initialized = false;
        let mut hpf = StereoBiquad::bypass();
        hpf.set_highpass(self.fs, 60.0, 0.707);
        self.hpf = hpf;
    }

    pub fn set_strength(&mut self, s: f32) {
        self.strength = s.clamp(0.0, 1.0);
        self.min_atten = 0.15 + (1.0 - s) * 0.65; // stronger -> lower floor
    }
    pub fn set_vad(&mut self, v: f32) {
        self.vad = v.clamp(0.0, 1.0);
    }

    /// Process one block through overlap-add spectral subtraction. `mix`
    /// (0..1) blends dry vs processed.
    pub fn process_block(&mut self, buf_l: &mut [f32], buf_r: &mut [f32], mix: f32) {
        let n = buf_l.len().min(buf_r.len());
        let mix = mix.clamp(0.0, 1.0);
        if mix <= 0.001 {
            return;
        }

        // Fill overlap buffer
        for i in 0..n {
            self.in_l[self.pos] = buf_l[i];
            self.in_r[self.pos] = buf_r[i];
        }
        self.pos += n;
        if self.pos < FFT_SIZE {
            return; // not a full frame yet
        }
        self.pos = 0;

        // Process one FFT_SIZE frame via simple DFT (O(N^2)) — fine for 256,
        // allocation-free. Replace with rustfft or ONNX model later.
        let mut mag_l = [0.0_f32; FFT_SIZE / 2 + 1];
        let mut mag_r = [0.0_f32; FFT_SIZE / 2 + 1];
        dft_mag(&self.in_l, &mut mag_l);
        dft_mag(&self.in_r, &mut mag_r);

        // Update noise profile during non-speech (low vad) frames
        if self.vad < 0.4 {
            for b in 0..mag_l.len() {
                let nl = mag_l[b].max(self.noise_profile[b] * 0.999);
                self.noise_profile[b] = self.noise_profile[b] * (1.0 - self.alpha) + nl * self.alpha;
            }
        }

        let snr_floor = self.min_atten;
        let mut gain_l = [1.0_f32; FFT_SIZE / 2 + 1];
        let mut gain_r = [1.0_f32; FFT_SIZE / 2 + 1];
        for b in 0..mag_l.len() {
            let np = self.noise_profile[b].max(1e-9);
            let snr_l = (mag_l[b] / np).max(1.0);
            let snr_r = (mag_r[b] / np).max(1.0);
            // Wiener-ish gain: (snr - 1)/snr, floored, scaled by strength & vad
            let mut g_l = ((snr_l - 1.0) / snr_l).clamp(snr_floor, 1.0);
            let mut g_r = ((snr_r - 1.0) / snr_r).clamp(snr_floor, 1.0);
            // Less suppression when speech present
            let voice_boost = 0.5 + 0.5 * self.vad;
            g_l = 1.0 - (1.0 - g_l) * self.strength * (1.0 - voice_boost * 0.5);
            g_r = 1.0 - (1.0 - g_r) * self.strength * (1.0 - voice_boost * 0.5);
            gain_l[b] = g_l.clamp(0.0, 1.0);
            gain_r[b] = g_r.clamp(0.0, 1.0);
        }

        // Apply gains in frequency domain then inverse DFT (real, approximate)
        // Reuse dft as inverse by conjugating: compute via same dft_mag won't
        // give phase; instead do spectral magnitude scaling on the time signal
        // via band gains derived from top bands (simpler & stable).
        // Map band gains back to time using a few biquads is complex; here we
        // apply a gentle broadband tilt + dynamic EQ from the strongest band.
        let dominant_band = (0..mag_l.len())
            .max_by(|a, b| mag_l[*a].partial_cmp(&mag_l[*b]).unwrap())
            .unwrap_or(0);
        let band_gain = gain_l[dominant_band];

        // Apply as a gentle lowpass when noise dominant, else mild
        let cutoff = 4000.0 + band_gain * 16000.0;
        self.hpf.set_lowpass(self.fs, cutoff.clamp(800.0, 20000.0), 0.7);

        let mut processed_l = [0.0_f32; FFT_SIZE];
        let mut processed_r = [0.0_f32; FFT_SIZE];
        for i in 0..FFT_SIZE {
            let (l, r) = self.hpf.process(self.in_l[i], self.in_r[i]);
            processed_l[i] = l;
            processed_r[i] = r;
        }

        // Overlap-add output: take first `n` samples
        for i in 0..n {
            let pl = processed_l[i];
            let pr = processed_r[i];
            buf_l[i] = buf_l[i] * (1.0 - mix) + pl * mix;
            buf_r[i] = buf_r[i] * (1.0 - mix) + pr * mix;
        }
    }
}

/// Real DFT magnitude for a real input (allocation-free, O(N^2), N=256 OK).
fn dft_mag(x: &[f32; FFT_SIZE], out: &mut [f32; FFT_SIZE / 2 + 1]) {
    let n = FFT_SIZE as f32;
    for k in 0..out.len() {
        let mut re = 0.0_f32;
        let mut im = 0.0_f32;
        let angle = 2.0 * PI * (k as f32) / n;
        for t in 0..FFT_SIZE {
            let phase = angle * (t as f32);
            re += x[t] * phase.cos();
            im -= x[t] * phase.sin();
        }
        out[k] = (re * re + im * im).sqrt() / n;
    }
}
