export type IntellipanMode = "Color" | "Modulation" | "Position";

export type BusMode =
  | "Normal"
  | "MixDownA"
  | "MixDownB"
  | "StereoRepeat"
  | "Composite"
  | "UpMix"
  | "Mono"
  | "LeftOnly"
  | "RightOnly"
  | "Invert";

export type TestToneMode = "Off" | "Sine440" | "PinkNoise" | "Sweep";

export const BUS_LABELS = ["A1", "A2", "A3", "A4", "A5", "B1", "B2", "B3"] as const;

export const BUS_MODES: BusMode[] = [
  "Normal",
  "MixDownA",
  "MixDownB",
  "StereoRepeat",
  "Composite",
  "UpMix",
  "Mono",
  "LeftOnly",
  "RightOnly",
  "Invert",
];

export const EQ_FREQUENCIES = [
  "25", "40", "63", "100", "160", "250", "400", "630",
  "1k", "1.6k", "2.5k", "4k", "6.3k", "10k", "16k",
] as const;

export const EQ_PRESETS: Record<string, number[]> = {
  Flat: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
  "Voz Broadcast": [-5, -4, -2, 2.5, 1.5, -1.5, -2.5, -1, 0.5, 1.5, 2.5, 3.5, 2.5, 1.5, 0.5],
  "Passos / Jogos": [-3, -2, -1, 0, 0.5, 1, 1.5, 2, 3, 4.5, 5, 4, 2.5, 1, 0],
  "Graves Quentes": [3.5, 4, 3.5, 2.5, 1.5, 0.5, -0.5, 0, 0.5, 0.5, 1, 1.5, 1, 0.5, 0],
  "Clareza Estúdio": [0.5, 1, 1, 0.5, 0, -1, -1, 0, 0.5, 1, 1.5, 2, 2.5, 2.5, 2],
  "Voz Limpa": [-2, -1, 0, 0, -1, -3, -3.5, -1.5, 0, 1, 2, 2.5, 2, 1.5, 1],
};

export const AI_FUNCTION = {
  STEM_SEPARATION: 0,
  AUTO_MIX: 1,
  SPEECH_MUSIC: 2,
  LOUDNESS: 3,
  AUTO_EQ: 4,
  ADV_NOISE: 5,
  AEC: 6,
  MASTERING: 7,
} as const;

export type MasteringPreset = "Streaming" | "Broadcast" | "Cd" | "Loud";

export const MASTERING_PRESETS: {
  id: MasteringPreset;
  idx: number;
  label: string;
  targetLufs: string;
  desc: string;
}[] = [
  { id: "Streaming", idx: 0, label: "Streaming", targetLufs: "-14 LUFS", desc: "YouTube, Twitch & Spotify" },
  { id: "Broadcast", idx: 1, label: "Broadcast", targetLufs: "-23 LUFS", desc: "Podcast, Voz & Rádio" },
  { id: "Cd", idx: 2, label: "CD / Música", targetLufs: "-16 LUFS", desc: "Dinâmica musical equilibrada" },
  { id: "Loud", idx: 3, label: "Loud / Punch", targetLufs: "-8 LUFS", desc: "Máximo impacto e volume" },
];

export interface StripAiState {
  enabled: boolean[];
  stem_vocal_gain: number;
  stem_drums_gain: number;
  stem_bass_gain: number;
  stem_other_gain: number;
  auto_mix_target_db: number;
  speech_confidence: number;
  music_confidence: number;
  noise_confidence: number;
  loudness_target_lufs: number;
  loudness_current_lufs: number;
  loudness_gain_db: number;
  auto_eq_enabled: boolean;
  auto_eq_strength: number;
  adv_noise_strength: number;
  aec_enabled: boolean;
  aec_depth_db: number;
  mastering_preset: MasteringPreset;
  mastering_strength: number;
}

export const DEFAULT_STRIP_AI: StripAiState = {
  enabled: [false, false, false, false, false, false, false, false],
  stem_vocal_gain: 1.0,
  stem_drums_gain: 1.0,
  stem_bass_gain: 1.0,
  stem_other_gain: 1.0,
  auto_mix_target_db: -16.0,
  speech_confidence: 0,
  music_confidence: 0,
  noise_confidence: 0,
  loudness_target_lufs: -14.0,
  loudness_current_lufs: -40.0,
  loudness_gain_db: 0,
  auto_eq_enabled: false,
  auto_eq_strength: 0.5,
  adv_noise_strength: 0.5,
  aec_enabled: false,
  aec_depth_db: -24.0,
  mastering_preset: "Broadcast",
  mastering_strength: 0.5,
};

export interface MasterAiState {
  enabled: boolean[];
  loudness_target_lufs: number;
  loudness_current_lufs: number;
  loudness_gain_db: number;
  mastering_preset: MasteringPreset;
  mastering_strength: number;
}

export const DEFAULT_MASTER_AI: MasterAiState = {
  enabled: [false, false, false, false, false, false, false, false],
  loudness_target_lufs: -14.0,
  loudness_current_lufs: -40.0,
  loudness_gain_db: 0,
  mastering_preset: "Broadcast",
  mastering_strength: 0.5,
};

export interface StripState {
  id: number;
  name: string;
  is_virtual: boolean;
  device_name: string | null;
  gain_db: number;
  pan_x: number;
  pan_y: number;
  intellipan_mode: IntellipanMode;
  eq_low: number;
  eq_mid: number;
  eq_high: number;
  hpf_hz: number;
  compressor: number;
  gate: number;
  denoiser: number;
  rnnoise_enabled: boolean;
  rnnoise_mix: number;
  limiter_db: number;
  reverb_send: number;
  delay_send: number;
  routes: boolean[];
  bus_sends_db: number[];
  pre_fader: boolean;
  mono: boolean;
  solo: boolean;
  mute: boolean;
  mute_center: boolean;
  phase_invert: boolean;
  stereo_width: number;
  duck_enable: boolean;
  ai?: StripAiState;
}

export interface BusState {
  id: number;
  label: string;
  name: string;
  is_virtual: boolean;
  device_name: string | null;
  gain_db: number;
  mono: boolean;
  mute: boolean;
  eq_enabled: boolean;
  limiter_enabled: boolean;
  mode: BusMode;
  eq_bands: number[];
  reverb_return: number;
  delay_return: number;
}

export interface MasterState {
  gain_db: number;
  mute: boolean;
  dim: boolean;
  mono: boolean;
  limiter_enabled: boolean;
  link_virtual_buses: boolean;
  balance: number;
  include_mic_in_master: boolean;
  send_master_to_obs: boolean;
  ai?: MasterAiState;
}

export interface ReverbState {
  enabled: boolean;
  room_size: number;
  damping: number;
  width: number;
  pre_delay_ms: number;
  wet_db: number;
}

export interface DelayState {
  enabled: boolean;
  time_ms: number;
  feedback: number;
  high_cut_hz: number;
  ping_pong: boolean;
  wet_db: number;
}

export interface DuckerState {
  enabled: boolean;
  trigger_strip: number;
  threshold_db: number;
  duck_depth_db: number;
  attack_ms: number;
  release_ms: number;
}

export interface FxState {
  reverb: ReverbState;
  delay: DelayState;
  ducker: DuckerState;
}

export interface DeckConfig {
  loaded_file: string | null;
  title: string;
  gain_db: number;
  looping: boolean;
  routes: boolean[];
  test_tone: TestToneMode;
}

export interface RecorderConfig {
  source_bus: number;
  output_dir: string;
}

export interface SoundpadSlot {
  id: number;
  name: string;
  color: string;
  file_path: string | null;
  builtin_sfx: string | null;
  gain_db: number;
  routes: boolean[];
}

export type MacroAction =
  | { type: "ToggleStripMute"; strip: number }
  | { type: "SetStripMute"; strip: number; mute: boolean }
  | { type: "SetStripGain"; strip: number; gain_db: number }
  | { type: "ToggleStripRoute"; strip: number; bus: number }
  | { type: "SetStripRoute"; strip: number; bus: number; enabled: boolean }
  | { type: "ToggleBusMute"; bus: number }
  | { type: "SetReverbSend"; strip: number; value: number }
  | { type: "ToggleDucker" }
  | { type: "TriggerSoundpad"; slot: number }
  | { type: "LoadPreset"; name: string };

export interface MacroButton {
  id: string;
  name: string;
  subtitle: string;
  color: string;
  shortcut: string;
  actions: MacroAction[];
}

export interface MixerState {
  strips: StripState[];
  buses: BusState[];
  master: MasterState;
  fx: FxState;
  deck: DeckConfig;
  recorder: RecorderConfig;
  soundpad: SoundpadSlot[];
  macros: MacroButton[];
  monitor_bus: number;
  active_preset: string;
}

export interface AudioDeviceInfo {
  name: string;
  description: string;
  is_default: boolean;
  is_easysound: boolean;
  channels: number;
  sample_rate: number;
}

export interface AudioDevicesSnapshot {
  input_devices: AudioDeviceInfo[];
  output_devices: AudioDeviceInfo[];
  virtual_devices_ready: boolean;
  server_name: string;
}

export interface AppStreamInfo {
  index: number;
  app_name: string;
  media_name: string;
  binary: string;
  sink_index: number;
  sink_name: string;
  volume_pct: number;
  muted: boolean;
}

export interface AudioTelemetry {
  strip_peaks_l: number[];
  strip_peaks_r: number[];
  strip_gr_db: number[];
  strip_vad: number[];
  bus_peaks_l: number[];
  bus_peaks_r: number[];
  bus_clip: boolean[];
  master_peak_l: number;
  master_peak_r: number;
  master_clip: boolean;
  deck_peak: number;
  deck_playing: boolean;
  deck_position_sec: number;
  deck_duration_sec: number;
  is_recording: boolean;
  recording_sec: number;
  recording_file: string | null;
  ducker_gr_db: number;
  monitor_lufs: number;
  spectrum: number[];
  cpu_load_pct: number;
  sample_rate: number;
  block_size: number;
  engine_running: boolean;
  strip_ai_class?: number[];
  strip_ai_lufs?: number[];
  master_ai_lufs?: number;
  master_ai_gain_db?: number;
}

export const EMPTY_TELEMETRY: AudioTelemetry = {
  strip_peaks_l: [0, 0, 0, 0, 0, 0, 0, 0],
  strip_peaks_r: [0, 0, 0, 0, 0, 0, 0, 0],
  strip_gr_db: [0, 0, 0, 0, 0, 0, 0, 0],
  strip_vad: [0, 0, 0, 0, 0, 0, 0, 0],
  bus_peaks_l: [0, 0, 0, 0, 0, 0, 0, 0],
  bus_peaks_r: [0, 0, 0, 0, 0, 0, 0, 0],
  bus_clip: [false, false, false, false, false, false, false, false],
  master_peak_l: 0,
  master_peak_r: 0,
  master_clip: false,
  deck_peak: 0,
  deck_playing: false,
  deck_position_sec: 0,
  deck_duration_sec: 0,
  is_recording: false,
  recording_sec: 0,
  recording_file: null,
  ducker_gr_db: 0,
  monitor_lufs: -70,
  spectrum: new Array(48).fill(0),
  cpu_load_pct: 0,
  sample_rate: 48000,
  block_size: 256,
  engine_running: false,
  strip_ai_class: [0, 0, 0, 0, 0, 0, 0, 0],
  strip_ai_lufs: [-70, -70, -70, -70, -70, -70, -70, -70],
  master_ai_lufs: -70,
  master_ai_gain_db: 0,
};

/* ========================================================================
   Preferências de aplicação (bandeja, tema) — espelho do AppConfig Rust
   ======================================================================== */

export interface ThemeColors {
  accent: string;
  accent_hover: string;
  bg_surface: string;
  bg_panel: string;
  bg_panel_strong: string;
  text: string;
  text_dim: string;
  border: string;
}

export interface AppConfig {
  start_in_tray: boolean;
  minimize_to_tray: boolean;
  theme: string;
  custom_theme: ThemeColors | null;
}

export const DEFAULT_APP_CONFIG: AppConfig = {
  start_in_tray: false,
  minimize_to_tray: true,
  theme: "easysound-dark",
  custom_theme: null,
};

/* Temas pré-definidos (paleta roxo/azul EasySound Pro) */
export interface ThemePreset {
  id: string;
  label: string;
  colors: ThemeColors;
}

export const THEME_PRESETS: ThemePreset[] = [
  {
    id: "easysound-dark",
    label: "EasySound Dark (Padrão)",
    colors: {
      accent: "#7C3AED",
      accent_hover: "#8B5CF6",
      bg_surface: "#080b10",
      bg_panel: "#0e131f",
      bg_panel_strong: "#111724",
      text: "#f1f5f9",
      text_dim: "#94a3b8",
      border: "rgba(148, 163, 184, 0.16)",
    },
  },
  {
    id: "royal-purple",
    label: "Royal Purple",
    colors: {
      accent: "#6D28D9",
      accent_hover: "#7C3AED",
      bg_surface: "#070410",
      bg_panel: "#0d0a17",
      bg_panel_strong: "#0f0c1c",
      text: "#faf5ff",
      text_dim: "#a78bfa",
      border: "rgba(109, 40, 217, 0.30)",
    },
  },
  {
    id: "deep-blue-night",
    label: "Deep Blue Night",
    colors: {
      accent: "#4F46E5",
      accent_hover: "#6366F1",
      bg_surface: "#05070f",
      bg_panel: "#0a0c16",
      bg_panel_strong: "#0c0e1a",
      text: "#eef2ff",
      text_dim: "#93a3c8",
      border: "rgba(79, 70, 229, 0.30)",
    },
  },
  {
    id: "electric-violet",
    label: "Electric Violet",
    colors: {
      accent: "#22D3EE",
      accent_hover: "#4ade80",
      bg_surface: "#03050a",
      bg_panel: "#070a12",
      bg_panel_strong: "#090d16",
      text: "#ccfbfc",
      text_dim: "#5eead4",
      border: "rgba(34, 211, 238, 0.35)",
    },
  },
  {
    id: "custom",
    label: "Personalizado",
    colors: {
      accent: "#7C3AED",
      accent_hover: "#8B5CF6",
      bg_surface: "#080b10",
      bg_panel: "#0e131f",
      bg_panel_strong: "#111724",
      text: "#f1f5f9",
      text_dim: "#94a3b8",
      border: "rgba(148, 163, 184, 0.16)",
    },
  },
];
