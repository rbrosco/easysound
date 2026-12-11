//! Speech vs Music vs Noise classification (advanced VAD).
//!
//! Classifies each strip's content per block using true 3-band spectral ratios,
//! zero-crossing rate, and envelope flux. Allocation-free, per-block.

use crate::audio::dsp::StereoBiquad;

pub struct SpeechMusicDetector {
    fs: f32,
    low_band: StereoBiquad,  // < 250 Hz (bass/rumble)
    mid_band: StereoBiquad,  // ~300..3400 Hz (speech core)
    high_band: StereoBiquad, // > 3800 Hz (sibilance / music HF)
    zcr_env: f32,
    flux_env: f32,
    tonality_env: f32,
    prev_mag_mean: f32,
    speech_hang: u32,
    music_hang: u32,
    noise_hang: u32,
    last_class: Class,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Class {
    Speech,
    Music,
    Noise,
    Unknown,
}

impl Default for Class {
    fn default() -> Self {
        Class::Unknown
    }
}

impl Class {
    pub fn as_u8(self) -> u8 {
        match self {
            Class::Unknown => 0,
            Class::Speech => 1,
            Class::Music => 2,
            Class::Noise => 3,
        }
    }
}

#[derive(Debug, Clone, Copy, Default)]
pub struct Classification {
    pub speech_confidence: f32, // 0..1
    pub music_confidence: f32,  // 0..1
    pub noise_confidence: f32,  // 0..1
    pub class: Class,
}

impl SpeechMusicDetector {
    pub fn new(fs: f32) -> Self {
        let mut low_band = StereoBiquad::bypass();
        low_band.set_lowpass(fs, 250.0, 0.707);

        let mut mid_band = StereoBiquad::bypass();
        mid_band.set_bandpass(fs, 1100.0, 0.75);

        let mut high_band = StereoBiquad::bypass();
        high_band.set_highpass(fs, 3800.0, 0.707);

        Self {
            fs,
            low_band,
            mid_band,
            high_band,
            zcr_env: 0.0,
            flux_env: 0.0,
            tonality_env: 0.0,
            prev_mag_mean: 0.0,
            speech_hang: 0,
            music_hang: 0,
            noise_hang: 0,
            last_class: Class::Unknown,
        }
    }

    pub fn reset(&mut self) {
        self.low_band = StereoBiquad::bypass();
        self.low_band.set_lowpass(self.fs, 250.0, 0.707);
        self.mid_band = StereoBiquad::bypass();
        self.mid_band.set_bandpass(self.fs, 1100.0, 0.75);
        self.high_band = StereoBiquad::bypass();
        self.high_band.set_highpass(self.fs, 3800.0, 0.707);
        self.zcr_env = 0.0;
        self.flux_env = 0.0;
        self.tonality_env = 0.0;
        self.prev_mag_mean = 0.0;
        self.speech_hang = 0;
        self.music_hang = 0;
        self.noise_hang = 0;
        self.last_class = Class::Unknown;
    }

    pub fn classify(&mut self, buf_l: &[f32], buf_r: &[f32]) -> Classification {
        let n = buf_l.len().min(buf_r.len());
        if n == 0 {
            return Classification::default();
        }

        let mut zcr_count = 0u32;
        let mut mag_sum = 0.0_f32;
        let mut low_e = 0.0_f32;
        let mut mid_e = 0.0_f32;
        let mut high_e = 0.0_f32;
        let mut total_e = 0.0_f32;
        let mut prev_m = 0.0_f32;

        for i in 0..n {
            let l = buf_l[i];
            let r = buf_r[i];
            let m = (l + r) * 0.5;
            total_e += m * m;

            let (ll, rr) = self.low_band.process(l, r);
            let (ml, mr) = self.mid_band.process(l, r);
            let (hl, hr) = self.high_band.process(l, r);
            low_e += (ll * ll + rr * rr) * 0.5;
            mid_e += (ml * ml + mr * mr) * 0.5;
            high_e += (hl * hl + hr * hr) * 0.5;
            mag_sum += m.abs();

            if i > 0 && ((m > 0.0) != (prev_m > 0.0)) {
                zcr_count += 1;
            }
            prev_m = m;
        }

        let n_f = n as f32;
        let total_rms = (total_e / n_f).sqrt();

        // Silence gate (~ -55 dBFS)
        if total_rms < 0.0018 {
            self.speech_hang = self.speech_hang.saturating_sub(1);
            self.music_hang = self.music_hang.saturating_sub(1);
            self.noise_hang = self.noise_hang.saturating_sub(1);
            self.last_class = Class::Unknown;
            return Classification::default();
        }

        let low_rms = (low_e / n_f).sqrt();
        let mid_rms = (mid_e / n_f).sqrt();
        let high_rms = (high_e / n_f).sqrt();
        let band_sum = (low_rms + mid_rms + high_rms).max(1e-9);

        let low_ratio = low_rms / band_sum;
        let mid_ratio = mid_rms / band_sum;
        let high_ratio = high_rms / band_sum;

        let zcr = (zcr_count as f32) / n_f.max(1.0);
        self.zcr_env = self.zcr_env * 0.88 + zcr * 0.12;

        let mag_mean = mag_sum / n_f;
        let flux = (mag_mean - self.prev_mag_mean).abs() / total_rms.max(1e-6);
        self.prev_mag_mean = mag_mean;
        self.flux_env = self.flux_env * 0.85 + flux * 0.15;

        // Mid dominance vs broadband flatness
        let tonality = mid_ratio;
        self.tonality_env = self.tonality_env * 0.88 + tonality * 0.12;

        let mut speech = 0.0_f32;
        let mut music = 0.0_f32;
        let mut noise = 0.0_f32;

        // Speech: mid-dominant, moderate ZCR, dynamic syllabic flux
        if mid_ratio > 0.42 {
            speech += 0.45;
        }
        if self.zcr_env > 0.02 && self.zcr_env < 0.25 {
            speech += 0.25;
        }
        if self.flux_env > 0.06 {
            speech += 0.15;
        }
        if low_ratio < 0.40 && high_ratio < 0.35 {
            speech += 0.15;
        }

        // Music: balanced low + mid + high energy, sustained envelope
        if low_ratio > 0.22 && high_ratio > 0.18 {
            music += 0.45;
        }
        if mid_ratio > 0.22 && mid_ratio < 0.55 {
            music += 0.25;
        }
        if self.flux_env > 0.02 && self.flux_env < 0.20 {
            music += 0.30;
        }

        // Noise: very high ZCR or extreme high/low skew with flat envelope
        if self.zcr_env >= 0.30 {
            noise += 0.45;
        }
        if high_ratio > 0.48 || low_ratio > 0.65 {
            noise += 0.35;
        }
        if self.flux_env < 0.04 && total_rms < 0.06 {
            noise += 0.20;
        }

        let sum = speech + music + noise;
        let (speech_c, music_c, noise_c) = if sum > 1e-6 {
            (speech / sum, music / sum, noise / sum)
        } else {
            (0.0, 0.0, 0.0)
        };

        let mut class = Class::Unknown;
        let best = speech_c.max(music_c).max(noise_c);
        if best > 0.38 {
            if best == speech_c {
                self.speech_hang = 12;
                self.music_hang = self.music_hang.saturating_sub(2);
                self.noise_hang = self.noise_hang.saturating_sub(2);
                class = Class::Speech;
            } else if best == music_c {
                self.music_hang = 12;
                self.speech_hang = self.speech_hang.saturating_sub(2);
                self.noise_hang = self.noise_hang.saturating_sub(2);
                class = Class::Music;
            } else {
                self.noise_hang = 12;
                self.speech_hang = self.speech_hang.saturating_sub(2);
                self.music_hang = self.music_hang.saturating_sub(2);
                class = Class::Noise;
            }
        } else if self.speech_hang > 0 {
            self.speech_hang -= 1;
            class = Class::Speech;
        } else if self.music_hang > 0 {
            self.music_hang -= 1;
            class = Class::Music;
        } else if self.noise_hang > 0 {
            self.noise_hang -= 1;
            class = Class::Noise;
        }
        self.last_class = class;

        Classification {
            speech_confidence: speech_c.clamp(0.0, 1.0),
            music_confidence: music_c.clamp(0.0, 1.0),
            noise_confidence: noise_c.clamp(0.0, 1.0),
            class,
        }
    }
}

/// Convert a content class to a suggested target dBFS level for auto-mix.
impl Classification {
    pub fn suggested_target_db(self) -> f32 {
        match self.class {
            Class::Speech => -18.0,
            Class::Music => -14.0,
            Class::Noise => -30.0,
            Class::Unknown => -20.0,
        }
    }
}
