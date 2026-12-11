//! Speech vs Music vs Noise classification (advanced VAD).
//!
//! Classifies each strip's content per block using spectral-flux, zero-crossing
//! rate and tonalness features. Allocation-free, per-block.

use crate::audio::dsp::{lin_to_db, StereoBiquad};

pub struct SpeechMusicDetector {
    fs: f32,
    // Band filters for feature extraction
    low_band: StereoBiquad,   // 80..250 Hz  (bass/rumble)
    mid_band: StereoBiquad,   // 300..3400 Hz (speech core)
    high_band: StereoBiquad,  // 4..8 kHz (sibilance / music HF)
    // Feature smoothers
    zcr_env: f32,
    flux_env: f32,
    tonality_env: f32,
    // Previous frame for spectral flux
    prev_mag_sum: f32,
    // Hangover counters to avoid flicker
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

pub struct Classification {
    pub speech_confidence: f32, // 0..1
    pub music_confidence: f32,  // 0..1
    pub noise_confidence: f32,  // 0..1
    pub class: Class,
}

impl SpeechMusicDetector {
    pub fn new(fs: f32) -> Self {
        Self {
            fs,
            low_band: StereoBiquad::bypass(),
            mid_band: StereoBiquad::bypass(),
            high_band: StereoBiquad::bypass(),
            zcr_env: 0.0,
            flux_env: 0.0,
            tonality_env: 0.0,
            prev_mag_sum: 0.0,
            speech_hang: 0,
            music_hang: 0,
            noise_hang: 0,
            last_class: Class::Unknown,
        }
    }
    pub fn reset(&mut self) {
        self.zcr_env = 0.0;
        self.flux_env = 0.0;
        self.tonality_env = 0.0;
        self.prev_mag_sum = 0.0;
        self.speech_hang = 0;
        self.music_hang = 0;
        self.noise_hang = 0;
        self.last_class = Class::Unknown;
    }

    pub fn classify(&mut self, buf_l: &[f32], buf_r: &[f32]) -> Classification {
        let fs = self.fs;
        let n = buf_l.len().min(buf_r.len());
        if n == 0 {
            return Classification {
                speech_confidence: 0.0,
                music_confidence: 0.0,
                noise_confidence: 0.0,
                class: Class::Unknown,
            };
        }

        // Re-tune band filters when fs changes is handled by caller; here just use fixed freqs.
        self.low_band
            .set_peaking(fs, 160.0, 1.2, 0.0); // energy measure via peaking ~ bandpass
        self.mid_band.set_peaking(fs, 1100.0, 1.0, 0.0);
        self.high_band.set_peaking(fs, 6000.0, 1.0, 0.0);

        let mut zcr_count = 0u32;
        let mut mag_sum = 0.0_f32;
        let mut low_e = 0.0_f32;
        let mut mid_e = 0.0_f32;
        let mut high_e = 0.0_f32;
        let mut total_e = 0.0_f32;
        let mut prev_l = 0.0_f32;
        let mut prev_r = 0.0_f32;

        // Simple zero crossing on mono
        for i in 0..n {
            let l = buf_l[i];
            let r = buf_r[i];
            let m = (l + r) * 0.5;
            total_e += m * m;

            let (ll, rr) = self.low_band.process(l, r);
            let (ml, mr) = self.mid_band.process(l, r);
            let (hl, hr) = self.high_band.process(l, r);
            low_e += ll * ll + rr * rr;
            mid_e += ml * ml + mr * mr;
            high_e += hl * hl + hr * hr;
            mag_sum += m.abs();

            if i > 0 {
                if (m > 0.0) != (prev_l > 0.0) {
                    zcr_count += 1;
                }
            }
            prev_l = m;
            prev_r = r;
        }

        let n_f = n as f32;
        let total_rms = (total_e / n_f).sqrt().max(1e-9);
        let low_ratio = (low_e / n_f).sqrt() / total_rms;
        let mid_ratio = (mid_e / n_f).sqrt() / total_rms;
        let high_ratio = (high_e / n_f).sqrt() / total_rms;
        let zcr = (zcr_count as f32) / n_f.max(1.0); // 0..1
        let zcr_env = (self.zcr_env * 0.9 + zcr * 0.1);
        self.zcr_env = zcr_env;

        // Spectral flux proxy: change in magnitude
        let flux = (mag_sum / n_f - self.prev_mag_sum).abs().max(0.0);
        self.prev_mag_sum = mag_sum / n_f;
        self.flux_env = self.flux_env * 0.85 + flux * 0.15;

        // Tonality: mid dominance vs broadband noise
        let tonality = if total_rms > 1e-6 {
            mid_ratio / (low_ratio + mid_ratio + high_ratio + 1e-6)
        } else {
            0.0
        };
        self.tonality_env = self.tonality_env * 0.9 + tonality * 0.1;

        // Heuristic scoring
        let mut speech = 0.0_f32;
        let mut music = 0.0_f32;
        let mut noise = 0.0_f32;

        // Speech: strong mid, moderate zcr (40..200 Hz), low flux, high tonality
        if mid_ratio > 0.4 {
            speech += 0.4;
        }
        if zcr_env > 0.04 && zcr_env < 0.35 {
            speech += 0.3;
        }
        if self.flux_env < 0.02 {
            speech += 0.2;
        }
        if self.tonality_env > 0.45 {
            speech += 0.1;
        }

        // Music: strong high + strong mid, higher flux, sustained tonality
        if high_ratio > 0.25 {
            music += 0.3;
        }
        if mid_ratio > 0.3 {
            music += 0.2;
        }
        if self.flux_env > 0.015 {
            music += 0.3;
        }
        if self.tonality_env > 0.5 {
            music += 0.2;
        }

        // Noise: broadband, low tonality, high low-band rumble or high hiss
        if self.tonality_env < 0.3 {
            noise += 0.4;
        }
        if low_ratio > 0.5 || high_ratio > 0.5 {
            noise += 0.3;
        }
        if self.flux_env < 0.008 && total_rms < 0.05 {
            noise += 0.3;
        }

        let sum = speech + music + noise;
        let (speech_c, music_c, noise_c) = if sum > 1e-6 {
            (speech / sum, music / sum, noise / sum)
        } else {
            (0.0, 0.0, 0.0)
        };

        // Hangover stabilization
        let mut class = Class::Unknown;
        let mut best = speech_c.max(music_c).max(noise_c);
        if best > 0.35 {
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
        } else {
            // Keep last class while hangover remains
            if self.speech_hang > 0 {
                self.speech_hang -= 1;
                class = Class::Speech;
            } else if self.music_hang > 0 {
                self.music_hang -= 1;
                class = Class::Music;
            } else if self.noise_hang > 0 {
                self.noise_hang -= 1;
                class = Class::Noise;
            }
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

/// Convert a dBFS peak to a rough class-aware target. Used by auto-mix.
impl Classification {
    pub fn suggested_target_db(self) -> f32 {
        match self.class {
            Class::Speech => -18.0,  // dialogue sits around -18 dBFS
            Class::Music => -14.0,   // music a bit hotter
            Class::Noise => -30.0,   // noise kept low
            Class::Unknown => -20.0,
        }
    }
}
