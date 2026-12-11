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

export type AtmosMode = "Off" | "Movie" | "Music" | "Gaming" | "Voice";

export const ATMOS_MODES: { id: AtmosMode; label: string; desc: string }[] = [
  { id: "Off", label: "Desligado", desc: "Estéreo original" },
  { id: "Movie", label: "Cinema 3D", desc: "Surround amplo + diálogo nítido + sub-grave" },
  { id: "Music", label: "Música", desc: "Palco aberto natural de estúdio/concerto" },
  { id: "Gaming", label: "Jogos 3D", desc: "Direção HRTF precisa para passos e tiros" },
  { id: "Voice", label: "Voz / Podcast", desc: "Projeção frontal clara e acolhedora" },
];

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

export const KZ_EDX_PRO_PROFILES: {
  id: string;
  label: string;
  short: string;
  desc: string;
  bands: number[];
}[] = [
  {
    id: "harman",
    label: "KZ EDX Pro (Harman)",
    short: "Harman",
    desc: "Limpa graves embolados, realça voz e remove agudos estridentes (uso diário / música / lives)",
    bands: [-0.5, 0.5, -0.5, -2.0, -2.5, -2.0, 0.5, 1.8, 2.5, 0.5, -2.5, -1.5, -3.5, -2.0, -1.0],
  },
  {
    id: "fps",
    label: "KZ EDX Pro (FPS)",
    short: "FPS Passos",
    desc: "Passos cristalinos e tiros sem fadiga auditiva no KZ EDX Pro",
    bands: [-3.0, -3.5, -3.5, -4.0, -3.0, -2.0, 0.5, 1.5, 2.0, 2.5, 1.5, 3.0, -3.5, -2.5, -1.0],
  },
  {
    id: "music",
    label: "KZ EDX Pro (Grave Limpo)",
    short: "Grave Limpo",
    desc: "Sub-grave encorpado e limpo sem abafar os médios nem cansar os ouvidos",
    bands: [1.5, 2.5, 1.5, -1.0, -2.5, -2.0, 0.5, 1.5, 2.0, 0.5, -2.0, -1.0, -3.5, -2.0, -0.5],
  },
];

export const EQ_PRESETS: Record<string, number[]> = {
  Flat: [0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0],
  "KZ EDX Pro (Harman)": KZ_EDX_PRO_PROFILES[0].bands,
  "KZ EDX Pro (FPS)": KZ_EDX_PRO_PROFILES[1].bands,
  "KZ EDX Pro (Grave Limpo)": KZ_EDX_PRO_PROFILES[2].bands,
  "SRS WOW HD": [2.5, 3.0, 2.0, 0.5, -0.5, -1.0, 0.0, 0.5, 1.0, 1.5, 2.5, 2.5, 2.0, 3.0, 2.5],
  "Atmos Cinema 3D": [3.0, 3.5, 2.5, 1.0, -0.5, -1.0, 0.5, 1.0, 1.5, 2.0, 2.5, 1.5, 0.5, 2.0, 2.5],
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

export interface MicCalibrationResult {
  strip_id: number;
  gain_db: number;
  hpf_hz: number;
  gate: number;
  compressor: number;
  deesser: number;
  warmth: number;
  rnnoise_enabled: boolean;
  rnnoise_mix: number;
  noise_floor_db: number;
  speech_rms_db: number;
}

export interface VoicePreset {
  id: string;
  label: string;
  desc: string;
  patch: Partial<StripState>;
}

export const VOICE_PRESETS: VoicePreset[] = [
  {
    id: "podcast-quente",
    label: "Podcast Quente",
    desc: "Grave encorpado + compressão suave + de-esser",
    patch: {
      hpf_hz: 80,
      eq_low: 2.5,
      eq_mid: -1.0,
      eq_high: 2.0,
      compressor: 3.8,
      gate: 2.0,
      deesser: 3.5,
      warmth: 4.5,
      rnnoise_enabled: true,
      rnnoise_mix: 0.9,
      bypass_fx: false,
    },
  },
  {
    id: "voz-cristalina",
    label: "Voz Cristalina",
    desc: "Clareza máxima para reuniões e Discord",
    patch: {
      hpf_hz: 95,
      eq_low: -1.0,
      eq_mid: 1.5,
      eq_high: 3.0,
      compressor: 3.0,
      gate: 2.4,
      deesser: 4.0,
      warmth: 2.0,
      rnnoise_enabled: true,
      rnnoise_mix: 1.0,
      bypass_fx: false,
    },
  },
  {
    id: "radio-fm",
    label: "Rádio FM",
    desc: "Presença forte, punch e calor de locução",
    patch: {
      hpf_hz: 85,
      eq_low: 3.5,
      eq_mid: 1.0,
      eq_high: 3.5,
      compressor: 5.5,
      gate: 2.5,
      deesser: 4.5,
      warmth: 6.5,
      rnnoise_enabled: true,
      rnnoise_mix: 0.95,
      bypass_fx: false,
    },
  },
  {
    id: "asmr-limpo",
    label: "ASMR / Suave",
    desc: "Super limpo, sem compressão agressiva",
    patch: {
      hpf_hz: 60,
      eq_low: 0.5,
      eq_mid: 0.0,
      eq_high: 1.5,
      compressor: 1.5,
      gate: 1.0,
      deesser: 2.5,
      warmth: 1.5,
      rnnoise_enabled: true,
      rnnoise_mix: 0.7,
      bypass_fx: false,
    },
  },
  {
    id: "flat",
    label: "Natural (Flat)",
    desc: "Sem coloração — som original limpo",
    patch: {
      hpf_hz: 0,
      eq_low: 0,
      eq_mid: 0,
      eq_high: 0,
      compressor: 0,
      gate: 0,
      deesser: 0,
      warmth: 0,
      bypass_fx: false,
    },
  },
];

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
  deesser?: number;
  warmth?: number;
  bypass_fx?: boolean;
  sync_delay_ms?: number;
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
  sync_delay_ms?: number;
}

export interface MasterState {
  gain_db: number;
  mute: boolean;
  dim: boolean;
  mono: boolean;
  limiter_enabled: boolean;
  limiter_ceiling_db?: number;
  link_virtual_buses: boolean;
  balance: number;
  include_mic_in_master: boolean;
  send_master_to_obs: boolean;
  mic_monitor_test?: boolean;
  bypass_fx?: boolean;
  bass_enhancer?: number;
  srs_wow?: number;
  atmos_mode?: AtmosMode;
  atmos_depth?: number;
  surround_71_enabled?: boolean;
  surround_71_room?: number;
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
  master_limiter_gr_db?: number;
  cough_mute_active?: boolean;
  calibrating_strip?: number;
  calibration_progress?: number;
}

export const EMPTY_TELEMETRY: AudioTelemetry = {
  strip_peaks_l: [0, 0, 0, 0, 0, 0, 0, 0, 0],
  strip_peaks_r: [0, 0, 0, 0, 0, 0, 0, 0, 0],
  strip_gr_db: [0, 0, 0, 0, 0, 0, 0, 0, 0],
  strip_vad: [0, 0, 0, 0, 0, 0, 0, 0, 0],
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
  strip_ai_class: [0, 0, 0, 0, 0, 0, 0, 0, 0],
  strip_ai_lufs: [-70, -70, -70, -70, -70, -70, -70, -70, -70],
  master_ai_lufs: -70,
  master_ai_gain_db: 0,
  master_limiter_gr_db: 0,
  cough_mute_active: false,
  calibrating_strip: -1,
  calibration_progress: 0,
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
  global_hotkeys_enabled: boolean;
  cough_shortcut: string;
  mic_mute_shortcut: string;
  master_mute_shortcut: string;
  enabled_strips?: boolean[];
  enabled_buses?: boolean[];
}

export const DEFAULT_ENABLED_STRIPS: boolean[] = [
  true, true, false, false, false, true, true, true, true,
];

export const DEFAULT_ENABLED_BUSES: boolean[] = [
  true, true, false, false, false, true, true, false,
];

export const DEFAULT_APP_CONFIG: AppConfig = {
  start_in_tray: false,
  minimize_to_tray: true,
  theme: "easysound-dark",
  custom_theme: null,
  global_hotkeys_enabled: true,
  cough_shortcut: "Ctrl+Shift+M",
  mic_mute_shortcut: "Ctrl+Shift+F1",
  master_mute_shortcut: "Ctrl+Shift+F2",
  enabled_strips: [...DEFAULT_ENABLED_STRIPS],
  enabled_buses: [...DEFAULT_ENABLED_BUSES],
};

export function normalizeAppConfig(cfg: AppConfig): AppConfig {
  const strips = [...DEFAULT_ENABLED_STRIPS];
  if (Array.isArray(cfg.enabled_strips)) {
    for (let i = 0; i < Math.min(cfg.enabled_strips.length, 9); i++) {
      strips[i] = Boolean(cfg.enabled_strips[i]);
    }
  }
  const buses = [...DEFAULT_ENABLED_BUSES];
  if (Array.isArray(cfg.enabled_buses)) {
    for (let i = 0; i < Math.min(cfg.enabled_buses.length, 8); i++) {
      buses[i] = Boolean(cfg.enabled_buses[i]);
    }
  }
  return {
    ...DEFAULT_APP_CONFIG,
    ...cfg,
    enabled_strips: strips,
    enabled_buses: buses,
  };
}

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
