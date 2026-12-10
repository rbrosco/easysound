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
};
