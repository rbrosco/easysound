//! AI Audio Processing Modules for EasySound Pro.
//!
//! This module implements 8 AI-powered audio functions on top of the existing
//! 48 kHz Rust DSP pipeline:
//!
//! 1. `stem_sep`   - Source/stem separation (vocals, drums, bass, other)
//! 2. `auto_mix`   - Intelligent auto-mixing (automatic gain riding across strips)
//! 3. `speech_music` - Speech vs music vs noise classification (advanced VAD)
//! 4. `loudness`   - AI loudness normalization to LUFS targets
//! 5. `auto_eq`    - Automatic EQ correction from spectral analysis
//! 6. `noise_sup`  - Advanced noise suppression beyond RNNoise
//! 7. `aec`        - Acoustic Echo Cancellation (system audio feedback)
//! 8. `mastering`  - AI-assisted mastering chain (comp + EQ + limiter)
//!
//! Design notes:
//! - All processors are real-time safe: fixed pre-allocated buffers, no heap
//!   allocation inside the per-block `process` path.
//! - Neural-model inference is abstracted behind `ModelRef` so an ONNX/candle
//!   backend can be plugged in later without changing the DSP loop.
//! - Where a full neural model is impractical per-block (e.g. stem separation
//!   at 48 kHz), a lightweight classical-DSP realization is provided that
//!   embodies the function, with a clear extension point for a model backend.

pub mod aec;
pub mod auto_eq;
pub mod auto_mix;
pub mod loudness;
pub mod mastering;
pub mod noise_sup;
pub mod speech_music;
pub mod stem_sep;

pub use stem_sep::StemGains;
pub use stem_sep::Stems;

use serde::{Deserialize, Serialize};

/// Unique id for each AI function, matching the UI toggle set.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub enum AiFunction {
    StemSeparation = 0,
    AutoMix = 1,
    SpeechMusicDetection = 2,
    LoudnessNormalization = 3,
    AutoEq = 4,
    AdvancedNoiseSuppression = 5,
    AcousticEchoCancellation = 6,
    AiMastering = 7,
}

impl AiFunction {
    pub const COUNT: usize = 8;

    pub fn name(self) -> &'static str {
        match self {
            AiFunction::StemSeparation => "Separação de Fontes (Stems)",
            AiFunction::AutoMix => "Auto-Mixagem Inteligente",
            AiFunction::SpeechMusicDetection => "Detecção Fala vs Música",
            AiFunction::LoudnessNormalization => "Normalização de Loudness (IA)",
            AiFunction::AutoEq => "Equalização Automática",
            AiFunction::AdvancedNoiseSuppression => "Supressão de Ruído Avançada",
            AiFunction::AcousticEchoCancellation => "Cancelamento de Eco (AEC)",
            AiFunction::AiMastering => "Mastering Assistido por IA",
        }
    }

    pub fn short(self) -> &'static str {
        match self {
            AiFunction::StemSeparation => "Stems",
            AiFunction::AutoMix => "Auto-Mix",
            AiFunction::SpeechMusicDetection => "Fala/Música",
            AiFunction::LoudnessNormalization => "Loudness IA",
            AiFunction::AutoEq => "EQ Automático",
            AiFunction::AdvancedNoiseSuppression => "Ruído Avançado",
            AiFunction::AcousticEchoCancellation => "AEC",
            AiFunction::AiMastering => "Mastering IA",
        }
    }

    pub fn all() -> [AiFunction; Self::COUNT] {
        [
            AiFunction::StemSeparation,
            AiFunction::AutoMix,
            AiFunction::SpeechMusicDetection,
            AiFunction::LoudnessNormalization,
            AiFunction::AutoEq,
            AiFunction::AdvancedNoiseSuppression,
            AiFunction::AcousticEchoCancellation,
            AiFunction::AiMastering,
        ]
    }
}

/// Per-strip AI runtime state. Stored in `StripState.ai` and reset per preset.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StripAiState {
    pub enabled: [bool; AiFunction::COUNT],
    // Stem separation: current stem gains (applied to the strip output)
    pub stem_vocal_gain: f32,
    pub stem_drums_gain: f32,
    pub stem_bass_gain: f32,
    pub stem_other_gain: f32,
    // Auto-mix target level per strip (LUFS-ish, -60..0)
    pub auto_mix_target_db: f32,
    // Speech/music classification confidence (0..1) and last class
    pub speech_confidence: f32,
    pub music_confidence: f32,
    pub noise_confidence: f32,
    // Loudness normalization
    pub loudness_target_lufs: f32,
    pub loudness_current_lufs: f32,
    pub loudness_gain_db: f32,
    // Auto EQ
    pub auto_eq_enabled: bool,
    pub auto_eq_strength: f32,
    // Advanced noise suppression
    pub adv_noise_strength: f32,
    // AEC
    pub aec_enabled: bool,
    pub aec_depth_db: f32,
    // Mastering (applied on master bus, mirrored per strip for UI)
    pub mastering_preset: MasteringPreset,
    pub mastering_strength: f32,
}

impl Default for StripAiState {
    fn default() -> Self {
        Self {
            enabled: [false; AiFunction::COUNT],
            stem_vocal_gain: 1.0,
            stem_drums_gain: 1.0,
            stem_bass_gain: 1.0,
            stem_other_gain: 1.0,
            auto_mix_target_db: -16.0,
            speech_confidence: 0.0,
            music_confidence: 0.0,
            noise_confidence: 0.0,
            loudness_target_lufs: -14.0,
            loudness_current_lufs: -40.0,
            loudness_gain_db: 0.0,
            auto_eq_enabled: false,
            auto_eq_strength: 0.5,
            adv_noise_strength: 0.5,
            aec_enabled: false,
            aec_depth_db: -24.0,
            mastering_preset: MasteringPreset::Broadcast,
            mastering_strength: 0.5,
        }
    }
}

/// Master-bus AI state.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasterAiState {
    pub enabled: [bool; AiFunction::COUNT],
    pub loudness_target_lufs: f32,
    pub loudness_current_lufs: f32,
    pub loudness_gain_db: f32,
    pub mastering_preset: MasteringPreset,
    pub mastering_strength: f32,
}

impl Default for MasterAiState {
    fn default() -> Self {
        Self {
            enabled: [false; AiFunction::COUNT],
            loudness_target_lufs: -14.0,
            loudness_current_lufs: -40.0,
            loudness_gain_db: 0.0,
            mastering_preset: MasteringPreset::Broadcast,
            mastering_strength: 0.5,
        }
    }
}

/// Named mastering presets with suggested target loudness and chain character.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum MasteringPreset {
    Streaming, // -14 LUFS, gentle
    Broadcast, // -23 LUFS, dialogue-focused
    Cd,        // -16 LUFS, music
    Loud,      // -8 LUFS, aggressive
}

impl Default for MasteringPreset {
    fn default() -> Self {
        MasteringPreset::Broadcast
    }
}

impl MasteringPreset {
    pub fn target_lufs(self) -> f32 {
        match self {
            MasteringPreset::Streaming => -14.0,
            MasteringPreset::Broadcast => -23.0,
            MasteringPreset::Cd => -16.0,
            MasteringPreset::Loud => -8.0,
        }
    }
    pub fn name(self) -> &'static str {
        match self {
            MasteringPreset::Streaming => "Streaming (-14 LUFS)",
            MasteringPreset::Broadcast => "Broadcast (-23 LUFS)",
            MasteringPreset::Cd => "CD / Música (-16 LUFS)",
            MasteringPreset::Loud => "Loud (-8 LUFS)",
        }
    }
}

/// Handle to an optional neural model backend. `None` means the classical-DSP
/// realization is used, which keeps the crate cross-platform and dependency-light.
#[derive(Debug, Clone, Default)]
pub struct ModelRef {
    pub loaded: bool,
    pub backend: Option<ModelBackend>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ModelBackend {
    Onnx,
    Candle,
    Librosa, // placeholder for future
}

impl ModelRef {
    pub fn is_available(self) -> bool {
        self.loaded && self.backend.is_some()
    }
}

/// Container owning all per-strip AI processors, one `AiChain` per strip + master.
pub struct AiChain {
    pub stem: stem_sep::StemSeparator,
    pub auto_mix: auto_mix::AutoMixer,
    pub speech_music: speech_music::SpeechMusicDetector,
    pub loudness: loudness::LoudnessNormalizer,
    pub auto_eq: auto_eq::AutoEq,
    pub noise_sup: noise_sup::AdvancedNoiseSuppression,
    pub aec: aec::AecProcessor,
    pub mastering: mastering::MasteringChain,
    pub fs: f32,
}

impl AiChain {
    pub fn new(fs: f32) -> Self {
        Self {
            stem: stem_sep::StemSeparator::new(fs),
            auto_mix: auto_mix::AutoMixer::new(fs),
            speech_music: speech_music::SpeechMusicDetector::new(fs),
            loudness: loudness::LoudnessNormalizer::new(fs),
            auto_eq: auto_eq::AutoEq::new(fs),
            noise_sup: noise_sup::AdvancedNoiseSuppression::new(fs),
            aec: aec::AecProcessor::new(fs),
            mastering: mastering::MasteringChain::new(fs),
            fs,
        }
    }

    pub fn reset(&mut self) {
        self.stem.reset();
        self.auto_mix.reset();
        self.speech_music.reset();
        self.loudness.reset();
        self.auto_eq.reset();
        self.noise_sup.reset();
        self.aec.reset();
        self.mastering.reset();
    }
}
