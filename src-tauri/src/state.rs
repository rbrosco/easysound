use serde::{Deserialize, Serialize};

pub const NUM_HW_STRIPS: usize = 5;
pub const NUM_VIRT_STRIPS: usize = 4;
pub const NUM_STRIPS: usize = NUM_HW_STRIPS + NUM_VIRT_STRIPS; // 9 (5 HW + VAIO, AUX, VAIO3, GAME)

pub const NUM_HW_BUSES: usize = 5; // A1..A5
pub const NUM_VIRT_BUSES: usize = 3; // B1..B3
pub const NUM_BUSES: usize = NUM_HW_BUSES + NUM_VIRT_BUSES; // 8

pub const EQ_FREQUENCIES: [f32; 15] = [
    25.0, 40.0, 63.0, 100.0, 160.0, 250.0, 400.0, 630.0,
    1000.0, 1600.0, 2500.0, 4000.0, 6300.0, 10000.0, 16000.0,
];

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum IntellipanMode {
    Color,
    Modulation,
    Position,
}

impl Default for IntellipanMode {
    fn default() -> Self {
        Self::Color
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum BusMode {
    Normal,
    MixDownA,
    MixDownB,
    StereoRepeat,
    Composite,
    UpMix,
    Mono,
    LeftOnly,
    RightOnly,
    Invert,
}

impl Default for BusMode {
    fn default() -> Self {
        Self::Normal
    }
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum TestToneMode {
    Off,
    Sine440,
    PinkNoise,
    Sweep,
}

impl Default for TestToneMode {
    fn default() -> Self {
        Self::Off
    }
}

fn default_rnnoise_mix() -> f32 {
    1.0
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct StripState {
    pub id: usize,
    pub name: String,
    pub is_virtual: bool,
    pub device_name: Option<String>,
    pub gain_db: f32,
    pub pan_x: f32,
    pub pan_y: f32,
    pub intellipan_mode: IntellipanMode,
    pub eq_low: f32,
    pub eq_mid: f32,
    pub eq_high: f32,
    pub hpf_hz: f32,
    pub compressor: f32,
    pub gate: f32,
    pub denoiser: f32,
    #[serde(default)]
    pub rnnoise_enabled: bool,
    #[serde(default = "default_rnnoise_mix")]
    pub rnnoise_mix: f32,
    pub limiter_db: f32,
    pub reverb_send: f32,
    pub delay_send: f32,
    pub routes: [bool; NUM_BUSES],
    pub bus_sends_db: [f32; NUM_BUSES],
    pub pre_fader: bool,
    pub mono: bool,
    pub solo: bool,
    pub mute: bool,
    pub mute_center: bool,
    pub phase_invert: bool,
    pub stereo_width: f32,
    pub duck_enable: bool,
    #[serde(default)]
    pub deesser: f32,
    #[serde(default)]
    pub warmth: f32,
    #[serde(default)]
    pub bypass_fx: bool,
    #[serde(default)]
    pub sync_delay_ms: f32,
    #[serde(default)]
    pub ai: crate::audio::ai::StripAiState,
}

impl StripState {
    pub fn default_hw(id: usize) -> Self {
        let mut routes = [false; NUM_BUSES];
        if id == 0 {
            routes[5] = true; // Mic -> B1 by default
        } else {
            routes[0] = true; // Other HW -> A1
        }
        Self {
            id,
            name: match id {
                0 => "Microfone".to_string(),
                _ => format!("Entrada {}", id + 1),
            },
            is_virtual: false,
            device_name: None,
            gain_db: 0.0,
            pan_x: 0.0,
            pan_y: 0.0,
            intellipan_mode: IntellipanMode::Color,
            eq_low: 0.0,
            eq_mid: 0.0,
            eq_high: 0.0,
            hpf_hz: 0.0,
            compressor: 0.0,
            gate: 0.0,
            denoiser: 0.0,
            rnnoise_enabled: id == 0,
            rnnoise_mix: 1.0,
            limiter_db: -0.3,
            reverb_send: 0.0,
            delay_send: 0.0,
            routes,
            bus_sends_db: [0.0; NUM_BUSES],
            pre_fader: false,
            mono: id == 0,
            solo: false,
            mute: false,
            mute_center: false,
            phase_invert: false,
            stereo_width: 1.0,
            duck_enable: false,
            deesser: 0.0,
            warmth: 0.0,
            bypass_fx: false,
            sync_delay_ms: 0.0,
            ai: crate::audio::ai::StripAiState::default(),
        }
    }

    pub fn default_virtual(id: usize) -> Self {
        let (name, device_name, duck) = match id {
            5 => ("Som do PC", Some("easysound_vaio.monitor".to_string()), true),
            6 => ("Discord / Chat", Some("easysound_aux.monitor".to_string()), false),
            7 => ("Web / Música", Some("easysound_vaio3.monitor".to_string()), true),
            _ => ("Games", Some("easysound_game.monitor".to_string()), false),
        };
        let mut routes = [false; NUM_BUSES];
        routes[0] = true; // Route to A1 (Main Speakers/Headphones)
        Self {
            id,
            name: name.to_string(),
            is_virtual: true,
            device_name,
            gain_db: 0.0,
            pan_x: 0.0,
            pan_y: 0.0,
            intellipan_mode: IntellipanMode::Position,
            eq_low: 0.0,
            eq_mid: 0.0,
            eq_high: 0.0,
            hpf_hz: 0.0,
            compressor: 0.0,
            gate: 0.0,
            denoiser: 0.0,
            rnnoise_enabled: id == 0,
            rnnoise_mix: 1.0,
            limiter_db: -0.3,
            reverb_send: 0.0,
            delay_send: 0.0,
            routes,
            bus_sends_db: [0.0; NUM_BUSES],
            pre_fader: false,
            mono: false,
            solo: false,
            mute: false,
            mute_center: false,
            phase_invert: false,
            stereo_width: 1.0,
            duck_enable: duck,
            deesser: 0.0,
            warmth: 0.0,
            bypass_fx: false,
            sync_delay_ms: 0.0,
            ai: crate::audio::ai::StripAiState::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct BusState {
    pub id: usize,
    pub label: String,
    pub name: String,
    pub is_virtual: bool,
    pub device_name: Option<String>,
    pub gain_db: f32,
    pub mono: bool,
    pub mute: bool,
    pub eq_enabled: bool,
    pub limiter_enabled: bool,
    pub mode: BusMode,
    pub eq_bands: [f32; 15],
    pub reverb_return: f32,
    pub delay_return: f32,
    #[serde(default)]
    pub sync_delay_ms: f32,
}

impl BusState {
    pub fn default_bus(id: usize) -> Self {
        let is_virtual = id >= NUM_HW_BUSES;
        let label = if !is_virtual {
            format!("A{}", id + 1)
        } else {
            format!("B{}", id - NUM_HW_BUSES + 1)
        };
        let name = match id {
            0 => "Saída Principal".to_string(),
            1 => "Fones de Ouvido".to_string(),
            2 => "Caixas 2".to_string(),
            3 => "HDMI / Aux".to_string(),
            4 => "Monitor Estúdio".to_string(),
            5 => "Mic Virtual B1".to_string(),
            6 => "Mic Stream B2".to_string(),
            _ => "Mic Gravação B3".to_string(),
        };
        let device_name = match id {
            5 => Some("pipe:b1".to_string()),
            6 => Some("pipe:b2".to_string()),
            7 => Some("pipe:b3".to_string()),
            _ => None,
        };
        Self {
            id,
            label,
            name,
            is_virtual,
            device_name,
            gain_db: 0.0,
            mono: false,
            mute: false,
            eq_enabled: false,
            limiter_enabled: true,
            mode: BusMode::Normal,
            eq_bands: [0.0; 15],
            reverb_return: 1.0,
            delay_return: 1.0,
            sync_delay_ms: 0.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReverbState {
    pub enabled: bool,
    pub room_size: f32,   // 0.0 .. 1.0
    pub damping: f32,     // 0.0 .. 1.0
    pub width: f32,       // 0.0 .. 1.0
    pub pre_delay_ms: f32,// 0.0 .. 120.0
    pub wet_db: f32,      // -40.0 .. +6.0
}

impl Default for ReverbState {
    fn default() -> Self {
        Self {
            enabled: true,
            room_size: 0.62,
            damping: 0.45,
            width: 0.85,
            pre_delay_ms: 18.0,
            wet_db: -6.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DelayState {
    pub enabled: bool,
    pub time_ms: f32,     // 20.0 .. 1200.0
    pub feedback: f32,    // 0.0 .. 0.90
    pub high_cut_hz: f32, // 800.0 .. 16000.0
    pub ping_pong: bool,
    pub wet_db: f32,      // -40.0 .. +6.0
}

impl Default for DelayState {
    fn default() -> Self {
        Self {
            enabled: true,
            time_ms: 340.0,
            feedback: 0.38,
            high_cut_hz: 5200.0,
            ping_pong: true,
            wet_db: -8.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DuckerState {
    pub enabled: bool,
    pub trigger_strip: usize,
    pub threshold_db: f32,  // -50.0 .. -5.0
    pub duck_depth_db: f32, // -36.0 .. 0.0
    pub attack_ms: f32,     // 5.0 .. 200.0
    pub release_ms: f32,    // 50.0 .. 2000.0
}

impl Default for DuckerState {
    fn default() -> Self {
        Self {
            enabled: false,
            trigger_strip: 0,
            threshold_db: -28.0,
            duck_depth_db: -14.0,
            attack_ms: 25.0,
            release_ms: 420.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct FxState {
    pub reverb: ReverbState,
    pub delay: DelayState,
    pub ducker: DuckerState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DeckConfig {
    pub loaded_file: Option<String>,
    pub title: String,
    pub gain_db: f32,
    pub looping: bool,
    pub routes: [bool; NUM_BUSES],
    pub test_tone: TestToneMode,
}

impl Default for DeckConfig {
    fn default() -> Self {
        let mut routes = [false; NUM_BUSES];
        routes[0] = true;
        routes[5] = true;
        Self {
            loaded_file: None,
            title: "Tape Deck / Player".to_string(),
            gain_db: -3.0,
            looping: false,
            routes,
            test_tone: TestToneMode::Off,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RecorderConfig {
    pub source_bus: usize,
    pub output_dir: String,
}

impl Default for RecorderConfig {
    fn default() -> Self {
        let dir = dirs::audio_dir()
            .or_else(dirs::home_dir)
            .map(|p| p.join("EasySound"))
            .unwrap_or_else(|| std::path::PathBuf::from("/tmp/EasySound"));
        Self {
            source_bus: 0,
            output_dir: dir.to_string_lossy().to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SoundpadSlot {
    pub id: usize,
    pub name: String,
    pub color: String,
    pub file_path: Option<String>,
    pub builtin_sfx: Option<String>,
    pub gain_db: f32,
    pub routes: [bool; NUM_BUSES],
}

impl SoundpadSlot {
    pub fn defaults() -> Vec<Self> {
        let mut r = [false; NUM_BUSES];
        r[0] = true;
        r[5] = true;
        vec![
            Self { id: 0, name: "Broadcast Chime".into(), color: "#F59E0B".into(), file_path: None, builtin_sfx: Some("chime".into()), gain_db: -4.0, routes: r },
            Self { id: 1, name: "Censor Bleep 1k".into(), color: "#EF4444".into(), file_path: None, builtin_sfx: Some("bleep".into()), gain_db: -6.0, routes: r },
            Self { id: 2, name: "Studio Sub Drop".into(), color: "#22D3EE".into(), file_path: None, builtin_sfx: Some("subdrop".into()), gain_db: -3.0, routes: r },
            Self { id: 3, name: "Alert Ping".into(), color: "#10B981".into(), file_path: None, builtin_sfx: Some("ping".into()), gain_db: -5.0, routes: r },
            Self { id: 4, name: "Rimshot Click".into(), color: "#A78BFA".into(), file_path: None, builtin_sfx: Some("rimshot".into()), gain_db: -4.0, routes: r },
            Self { id: 5, name: "Synth Brass Hit".into(), color: "#F97316".into(), file_path: None, builtin_sfx: Some("brass".into()), gain_db: -5.0, routes: r },
            Self { id: 6, name: "Custom Slot 7".into(), color: "#64748B".into(), file_path: None, builtin_sfx: None, gain_db: 0.0, routes: r },
            Self { id: 7, name: "Custom Slot 8".into(), color: "#64748B".into(), file_path: None, builtin_sfx: None, gain_db: 0.0, routes: r },
        ]
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum MacroAction {
    ToggleStripMute { strip: usize },
    SetStripMute { strip: usize, mute: bool },
    SetStripGain { strip: usize, gain_db: f32 },
    ToggleStripRoute { strip: usize, bus: usize },
    SetStripRoute { strip: usize, bus: usize, enabled: bool },
    ToggleBusMute { bus: usize },
    SetReverbSend { strip: usize, value: f32 },
    ToggleDucker,
    TriggerSoundpad { slot: usize },
    LoadPreset { name: String },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MacroButton {
    pub id: String,
    pub name: String,
    pub subtitle: String,
    pub color: String,
    pub shortcut: String,
    pub actions: Vec<MacroAction>,
}

impl MacroButton {
    pub fn defaults() -> Vec<Self> {
        vec![
            Self {
                id: "mute-mic".into(),
                name: "Toggle Mic Mute".into(),
                subtitle: "IN 1 Mute ON/OFF".into(),
                color: "#EF4444".into(),
                shortcut: "F1".into(),
                actions: vec![MacroAction::ToggleStripMute { strip: 0 }],
            },
            Self {
                id: "brb-mode".into(),
                name: "BRB / Privacy".into(),
                subtitle: "Mute Mic + Dim Music".into(),
                color: "#F59E0B".into(),
                shortcut: "F2".into(),
                actions: vec![
                    MacroAction::SetStripMute { strip: 0, mute: true },
                    MacroAction::SetStripGain { strip: 7, gain_db: -12.0 },
                ],
            },
            Self {
                id: "live-talk".into(),
                name: "On Air / Talk".into(),
                subtitle: "Unmute Mic + Auto-Duck".into(),
                color: "#10B981".into(),
                shortcut: "F3".into(),
                actions: vec![
                    MacroAction::SetStripMute { strip: 0, mute: false },
                    MacroAction::ToggleDucker,
                ],
            },
            Self {
                id: "epic-voice".into(),
                name: "Epic Reverb Voice".into(),
                subtitle: "Send Mic to Reverb Hall".into(),
                color: "#A78BFA".into(),
                shortcut: "F4".into(),
                actions: vec![MacroAction::SetReverbSend { strip: 0, value: 5.5 }],
            },
            Self {
                id: "dry-voice".into(),
                name: "Dry Broadcast Voice".into(),
                subtitle: "Clear Mic FX Sends".into(),
                color: "#22D3EE".into(),
                shortcut: "F5".into(),
                actions: vec![MacroAction::SetReverbSend { strip: 0, value: 0.0 }],
            },
            Self {
                id: "bleep-censor".into(),
                name: "Censor Bleep".into(),
                subtitle: "Trigger 1kHz Tone".into(),
                color: "#F97316".into(),
                shortcut: "F6".into(),
                actions: vec![MacroAction::TriggerSoundpad { slot: 1 }],
            },
        ]
    }
}

fn default_master_ceiling_db() -> f32 {
    -0.5
}

fn default_atmos_depth() -> f32 {
    5.0
}

fn default_surround_71_room() -> f32 {
    5.5
}

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq)]
pub enum AtmosMode {
    Off,
    Movie,
    Music,
    Gaming,
    Voice,
}

impl Default for AtmosMode {
    fn default() -> Self {
        Self::Off
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MasterState {
    pub gain_db: f32,
    pub mute: bool,
    pub dim: bool,
    pub mono: bool,
    pub limiter_enabled: bool,
    #[serde(default = "default_master_ceiling_db")]
    pub limiter_ceiling_db: f32,
    pub link_virtual_buses: bool,
    pub balance: f32,
    #[serde(default)]
    pub include_mic_in_master: bool,
    #[serde(default)]
    pub send_master_to_obs: bool,
    #[serde(default)]
    pub mic_monitor_test: bool,
    #[serde(default)]
    pub bypass_fx: bool,
    #[serde(default)]
    pub bass_enhancer: f32,
    #[serde(default)]
    pub srs_wow: f32,
    #[serde(default)]
    pub atmos_mode: AtmosMode,
    #[serde(default = "default_atmos_depth")]
    pub atmos_depth: f32,
    #[serde(default)]
    pub surround_71_enabled: bool,
    #[serde(default = "default_surround_71_room")]
    pub surround_71_room: f32,
    #[serde(default)]
    pub ai: crate::audio::ai::MasterAiState,
}

impl Default for MasterState {
    fn default() -> Self {
        Self {
            gain_db: 0.0,
            mute: false,
            dim: false,
            mono: false,
            limiter_enabled: true,
            limiter_ceiling_db: default_master_ceiling_db(),
            link_virtual_buses: false,
            balance: 0.0,
            include_mic_in_master: false,
            send_master_to_obs: true,
            mic_monitor_test: false,
            bypass_fx: false,
            bass_enhancer: 0.0,
            srs_wow: 0.0,
            atmos_mode: AtmosMode::Off,
            atmos_depth: default_atmos_depth(),
            surround_71_enabled: false,
            surround_71_room: default_surround_71_room(),
            ai: crate::audio::ai::MasterAiState::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct MixerState {
    pub strips: Vec<StripState>,
    pub buses: Vec<BusState>,
    #[serde(default)]
    pub master: MasterState,
    pub fx: FxState,
    pub deck: DeckConfig,
    pub recorder: RecorderConfig,
    pub soundpad: Vec<SoundpadSlot>,
    pub macros: Vec<MacroButton>,
    pub monitor_bus: usize,
    pub active_preset: String,
}

impl Default for MixerState {
    fn default() -> Self {
        let mut strips = Vec::with_capacity(NUM_STRIPS);
        for i in 0..NUM_HW_STRIPS {
            strips.push(StripState::default_hw(i));
        }
        for i in NUM_HW_STRIPS..NUM_STRIPS {
            strips.push(StripState::default_virtual(i));
        }
        let buses = (0..NUM_BUSES).map(BusState::default_bus).collect();
        Self {
            strips,
            buses,
            master: MasterState::default(),
            fx: FxState::default(),
            deck: DeckConfig::default(),
            recorder: RecorderConfig::default(),
            soundpad: SoundpadSlot::defaults(),
            macros: MacroButton::defaults(),
            monitor_bus: NUM_BUSES, // 8 = MASTER
            active_preset: "Default Studio".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioDeviceInfo {
    pub name: String,
    pub description: String,
    pub is_default: bool,
    pub is_easysound: bool,
    pub channels: u32,
    pub sample_rate: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppStreamInfo {
    pub index: u32,
    pub app_name: String,
    pub media_name: String,
    pub binary: String,
    pub sink_index: u32,
    pub sink_name: String,
    pub volume_pct: u32,
    pub muted: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioDevicesSnapshot {
    pub input_devices: Vec<AudioDeviceInfo>,
    pub output_devices: Vec<AudioDeviceInfo>,
    pub virtual_devices_ready: bool,
    pub server_name: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioTelemetry {
    pub strip_peaks_l: [f32; NUM_STRIPS],
    pub strip_peaks_r: [f32; NUM_STRIPS],
    pub strip_gr_db: [f32; NUM_STRIPS],
    pub strip_vad: [f32; NUM_STRIPS],
    pub bus_peaks_l: [f32; NUM_BUSES],
    pub bus_peaks_r: [f32; NUM_BUSES],
    pub bus_clip: [bool; NUM_BUSES],
    pub master_peak_l: f32,
    pub master_peak_r: f32,
    pub master_clip: bool,
    pub deck_peak: f32,
    pub deck_playing: bool,
    pub deck_position_sec: f32,
    pub deck_duration_sec: f32,
    pub is_recording: bool,
    pub recording_sec: f32,
    pub recording_file: Option<String>,
    pub ducker_gr_db: f32,
    pub monitor_lufs: f32,
    pub spectrum: Vec<f32>,
    pub cpu_load_pct: f32,
    pub sample_rate: u32,
    pub block_size: usize,
    pub engine_running: bool,
    #[serde(default)]
    pub strip_ai_class: [u8; NUM_STRIPS],
    #[serde(default)]
    pub strip_ai_lufs: [f32; NUM_STRIPS],
    #[serde(default)]
    pub master_ai_lufs: f32,
    #[serde(default)]
    pub master_ai_gain_db: f32,
    #[serde(default)]
    pub master_limiter_gr_db: f32,
    #[serde(default)]
    pub cough_mute_active: bool,
    #[serde(default = "default_calibrating_strip")]
    pub calibrating_strip: i8,
    #[serde(default)]
    pub calibration_progress: f32,
}

fn default_calibrating_strip() -> i8 {
    -1
}
