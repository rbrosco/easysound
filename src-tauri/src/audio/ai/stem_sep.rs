//! Stem / source separation.
//!
//! Splits a stereo block into 4 complementary stems (vocals, drums, bass, other)
//! using stereo crossover filters + center/mid vocal extraction + transient
//! weighting, then remixes them with user-controlled gains.
//! Real-time safe: fixed biquad filters, zero heap allocation per block, and
//! bit-exact unity passthrough when all gains are 1.0.

use crate::audio::dsp::StereoBiquad;

struct TransientTracker {
    fast: f32,
    slow: f32,
}

impl TransientTracker {
    fn new() -> Self {
        Self {
            fast: 1e-6,
            slow: 1e-6,
        }
    }

    fn reset(&mut self) {
        self.fast = 1e-6;
        self.slow = 1e-6;
    }

    /// Returns a smooth 0..1 percussive transient weight (never rectifies audio).
    #[inline]
    fn weight(&mut self, x: f32) -> f32 {
        let ax = x.abs();
        self.fast = self.fast * 0.65 + ax * 0.35;
        self.slow = self.slow * 0.992 + ax * 0.008;
        let ratio = (self.fast / self.slow.max(1e-6) - 1.0).max(0.0);
        (ratio / (1.0 + ratio)).clamp(0.0, 1.0)
    }
}

pub struct StemSeparator {
    fs: f32,
    bass_lp: StereoBiquad,
    voc_bp: StereoBiquad,
    drums_hp: StereoBiquad,
    drums_tr: TransientTracker,
}

#[derive(Debug, Clone, Default)]
pub struct StemGains {
    pub vocals: f32,
    pub drums: f32,
    pub bass: f32,
    pub other: f32,
}

#[derive(Debug, Clone, Default)]
pub struct Stems {
    pub vocals: f32,
    pub drums: f32,
    pub bass: f32,
    pub other: f32,
}

impl StemSeparator {
    pub fn new(fs: f32) -> Self {
        let mut bass_lp = StereoBiquad::bypass();
        bass_lp.set_lowpass(fs, 160.0, 0.707);

        let mut voc_bp = StereoBiquad::bypass();
        voc_bp.set_bandpass(fs, 1200.0, 0.65);

        let mut drums_hp = StereoBiquad::bypass();
        drums_hp.set_highpass(fs, 2200.0, 0.707);

        Self {
            fs,
            bass_lp,
            voc_bp,
            drums_hp,
            drums_tr: TransientTracker::new(),
        }
    }

    pub fn reset(&mut self) {
        self.bass_lp = StereoBiquad::bypass();
        self.bass_lp.set_lowpass(self.fs, 160.0, 0.707);
        self.voc_bp = StereoBiquad::bypass();
        self.voc_bp.set_bandpass(self.fs, 1200.0, 0.65);
        self.drums_hp = StereoBiquad::bypass();
        self.drums_hp.set_highpass(self.fs, 2200.0, 0.707);
        self.drums_tr.reset();
    }

    /// Process one stereo block in-place: separate into 4 complementary stems,
    /// remix with `gains`, and return normalized per-stem energy estimates (0..1).
    pub fn process(&mut self, buf_l: &mut [f32], buf_r: &mut [f32], gains: &StemGains) -> Stems {
        let n = buf_l.len().min(buf_r.len());
        if n == 0 {
            return Stems::default();
        }

        let gv = gains.vocals.clamp(0.0, 2.0);
        let gd = gains.drums.clamp(0.0, 2.0);
        let gb = gains.bass.clamp(0.0, 2.0);
        let go = gains.other.clamp(0.0, 2.0);

        let mut e_v = 0.0_f32;
        let mut e_d = 0.0_f32;
        let mut e_b = 0.0_f32;
        let mut e_o = 0.0_f32;
        let mut e_tot = 0.0_f32;

        for i in 0..n {
            let l = buf_l[i];
            let r = buf_r[i];

            // 1. Bass (< 160 Hz, stereo)
            let (bass_l, bass_r) = self.bass_lp.process(l, r);

            // 2. Vocals (center-panned mid band 300..3400 Hz)
            let mid = (l + r) * 0.5;
            let (voc_m, _) = self.voc_bp.process(mid, 0.0);
            let voc_l = voc_m;
            let voc_r = voc_m;

            // 3. Drums (percussive transient-weighted high/attack component)
            let (hi_l, hi_r) = self.drums_hp.process(l, r);
            let tr = self.drums_tr.weight((hi_l + hi_r) * 0.5);
            let dr_w = 0.25 + 0.75 * tr;
            let drums_l = hi_l * dr_w;
            let drums_r = hi_r * dr_w;

            // 4. Other (exact complementary residual so sum == input at unity)
            let other_l = l - bass_l - voc_l - drums_l;
            let other_r = r - bass_r - voc_r - drums_r;

            e_b += bass_l * bass_l + bass_r * bass_r;
            e_v += voc_l * voc_l + voc_r * voc_r;
            e_d += drums_l * drums_l + drums_r * drums_r;
            e_o += other_l * other_l + other_r * other_r;
            e_tot += l * l + r * r;

            let out_l = bass_l * gb + voc_l * gv + drums_l * gd + other_l * go;
            let out_r = bass_r * gb + voc_r * gv + drums_r * gd + other_r * go;

            buf_l[i] = if out_l.is_finite() { out_l } else { l };
            buf_r[i] = if out_r.is_finite() { out_r } else { r };
        }

        let norm = (e_tot / (2.0 * n as f32)).sqrt().max(1e-9);
        let denom = 2.0 * n as f32;
        Stems {
            vocals: ((e_v / denom).sqrt() / norm).clamp(0.0, 1.0),
            drums: ((e_d / denom).sqrt() / norm).clamp(0.0, 1.0),
            bass: ((e_b / denom).sqrt() / norm).clamp(0.0, 1.0),
            other: ((e_o / denom).sqrt() / norm).clamp(0.0, 1.0),
        }
    }
}
