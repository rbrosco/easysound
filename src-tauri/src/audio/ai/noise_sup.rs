//! Advanced noise suppression.
//!
//! Real-time 3-band adaptive noise-floor Wiener-style suppressor + 65 Hz rumble
//! filter, guided by voice activity confidence (`vad`) so speech stays crisp
//! while steady background noise (fans, hum, hiss) is cleanly attenuated.
//! Zero-latency, low-CPU, allocation-free per block.

use crate::audio::dsp::StereoBiquad;

pub struct AdvancedNoiseSuppression {
    fs: f32,
    hpf: StereoBiquad,
    low_lp: StereoBiquad,
    high_hp: StereoBiquad,
    /// Adaptive noise floor RMS per band (low, mid, high)
    noise_floor: [f32; 3],
    /// Smoothed band gain (0..1)
    band_gain: [f32; 3],
    vad: f32,
    strength: f32,
    min_atten: f32,
}

impl AdvancedNoiseSuppression {
    pub fn new(fs: f32) -> Self {
        let mut hpf = StereoBiquad::bypass();
        hpf.set_highpass(fs, 65.0, 0.707);

        let mut low_lp = StereoBiquad::bypass();
        low_lp.set_lowpass(fs, 300.0, 0.707);

        let mut high_hp = StereoBiquad::bypass();
        high_hp.set_highpass(fs, 3600.0, 0.707);

        Self {
            fs,
            hpf,
            low_lp,
            high_hp,
            noise_floor: [1e-4; 3],
            band_gain: [1.0; 3],
            vad: 0.0,
            strength: 0.5,
            min_atten: 0.25,
        }
    }

    pub fn reset(&mut self) {
        self.hpf = StereoBiquad::bypass();
        self.hpf.set_highpass(self.fs, 65.0, 0.707);
        self.low_lp = StereoBiquad::bypass();
        self.low_lp.set_lowpass(self.fs, 300.0, 0.707);
        self.high_hp = StereoBiquad::bypass();
        self.high_hp.set_highpass(self.fs, 3600.0, 0.707);
        self.noise_floor = [1e-4; 3];
        self.band_gain = [1.0; 3];
        self.vad = 0.0;
    }

    pub fn set_strength(&mut self, s: f32) {
        self.strength = s.clamp(0.0, 1.0);
        // Stronger suppression lowers the attenuation floor down to ~-24 dB (0.06)
        self.min_atten = (0.06 + (1.0 - self.strength) * 0.64).clamp(0.06, 1.0);
    }

    pub fn set_vad(&mut self, v: f32) {
        self.vad = v.clamp(0.0, 1.0);
    }

    /// Process one block in-place with 3-band adaptive Wiener suppression.
    /// `mix` (0..1) blends dry vs suppressed signal.
    pub fn process_block(&mut self, buf_l: &mut [f32], buf_r: &mut [f32], mix: f32) {
        let n = buf_l.len().min(buf_r.len());
        let mix = mix.clamp(0.0, 1.0);
        if n == 0 || mix <= 0.001 {
            return;
        }

        // Fixed stack buffers (BLOCK_SIZE is 256; support up to 1024 without alloc)
        let n_proc = n.min(1024);
        let mut low_l = [0.0_f32; 1024];
        let mut low_r = [0.0_f32; 1024];
        let mut mid_l = [0.0_f32; 1024];
        let mut mid_r = [0.0_f32; 1024];
        let mut hi_l = [0.0_f32; 1024];
        let mut hi_r = [0.0_f32; 1024];

        let mut e = [0.0_f32; 3];

        for i in 0..n_proc {
            // Remove sub-65 Hz rumble first
            let (hl, hr) = self.hpf.process(buf_l[i], buf_r[i]);
            let (ll, lr) = self.low_lp.process(hl, hr);
            let (ul, ur) = self.high_hp.process(hl, hr);
            let ml = hl - ll - ul;
            let mr = hr - lr - ur;

            low_l[i] = ll;
            low_r[i] = lr;
            mid_l[i] = ml;
            mid_r[i] = mr;
            hi_l[i] = ul;
            hi_r[i] = ur;

            e[0] += (ll * ll + lr * lr) * 0.5;
            e[1] += (ml * ml + mr * mr) * 0.5;
            e[2] += (ul * ul + ur * ur) * 0.5;
        }

        let inv_n = 1.0 / n_proc as f32;
        let rms = [
            (e[0] * inv_n).sqrt(),
            (e[1] * inv_n).sqrt(),
            (e[2] * inv_n).sqrt(),
        ];

        // Update noise floor estimate quickly downward, slowly upward during non-speech
        let floor_cap = 0.05; // Never treat loud audio (> -26 dBFS) as noise floor
        for b in 0..3 {
            let cur = rms[b].min(floor_cap);
            if cur < self.noise_floor[b] {
                self.noise_floor[b] = self.noise_floor[b] * 0.92 + cur * 0.08;
            } else if self.vad < 0.35 {
                self.noise_floor[b] = self.noise_floor[b] * 0.985 + cur * 0.015;
            }
            self.noise_floor[b] = self.noise_floor[b].max(1e-5);
        }

        // Compute per-band Wiener-style gain with smooth attack/release
        let block_sec = n_proc as f32 / self.fs.max(8000.0);
        let open_coeff = 1.0 - (-block_sec / 0.015).exp();  // 15 ms fast open for speech onset
        let close_coeff = 1.0 - (-block_sec / 0.120).exp(); // 120 ms smooth close

        for b in 0..3 {
            // Mid band gets extra protection when VAD detects voice
            let vad_protect = if b == 1 { self.vad * 0.65 } else { self.vad * 0.30 };
            let threshold = self.noise_floor[b] * (1.4 + self.strength * 2.2);
            let snr = rms[b] / threshold.max(1e-6);
            // Smooth Wiener transfer: snr^2 / (1 + snr^2)
            let wiener = (snr * snr) / (1.0 + snr * snr);
            let raw_g = wiener.max(self.min_atten);
            let target_g = (raw_g + (1.0 - raw_g) * vad_protect).clamp(self.min_atten, 1.0);

            let coeff = if target_g > self.band_gain[b] {
                open_coeff
            } else {
                close_coeff
            };
            self.band_gain[b] += (target_g - self.band_gain[b]) * coeff;
        }

        let g0 = self.band_gain[0];
        let g1 = self.band_gain[1];
        let g2 = self.band_gain[2];
        let dry = 1.0 - mix;

        for i in 0..n_proc {
            let wet_l = low_l[i] * g0 + mid_l[i] * g1 + hi_l[i] * g2;
            let wet_r = low_r[i] * g0 + mid_r[i] * g1 + hi_r[i] * g2;
            buf_l[i] = buf_l[i] * dry + wet_l * mix;
            buf_r[i] = buf_r[i] * dry + wet_r * mix;
        }
    }
}
