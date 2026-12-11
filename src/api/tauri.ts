import { invoke } from "@tauri-apps/api/core";
import { listen, type UnlistenFn } from "@tauri-apps/api/event";
import { open } from "@tauri-apps/plugin-dialog";
import type {
  AppConfig,
  AppStreamInfo,
  AudioDevicesSnapshot,
  AudioTelemetry,
  BusState,
  DeckConfig,
  FxState,
  MacroButton,
  MasterState,
  MicCalibrationResult,
  MixerState,
  SoundpadSlot,
  StripState,
} from "../types/mixer";

export const api = {
  getMixerState: () => invoke<MixerState>("get_mixer_state"),
  updateStrip: (strip: StripState) => invoke<MixerState>("update_strip", { strip }),
  updateBus: (bus: BusState) => invoke<MixerState>("update_bus", { bus }),
  updateMaster: (master: MasterState) => invoke<MixerState>("update_master", { master }),
  updateFx: (fx: FxState) => invoke<MixerState>("update_fx", { fx }),
  updateDeckConfig: (deck: DeckConfig) => invoke<MixerState>("update_deck_config", { deck }),
  deckLoadFile: (path: string) => invoke<[string, number]>("deck_load_file", { path }),
  deckTransport: (action: string, seekSec?: number) =>
    invoke<void>("deck_transport", { action, seekSec: seekSec ?? null }),
  recorderStart: () => invoke<string>("recorder_start"),
  recorderStop: () => invoke<string | null>("recorder_stop"),
  setRecorderBus: (busId: number) => invoke<MixerState>("set_recorder_bus", { busId }),
  setMonitorBus: (busId: number) => invoke<MixerState>("set_monitor_bus", { busId }),
  triggerSoundpad: (slotId: number) => invoke<void>("trigger_soundpad", { slotId }),
  updateSoundpadSlot: (slot: SoundpadSlot) => invoke<MixerState>("update_soundpad_slot", { slot }),
  executeMacro: (macroId: string) => invoke<MixerState>("execute_macro", { macroId }),
  saveMacros: (macros: MacroButton[]) => invoke<MixerState>("save_macros", { macros }),
  getAudioDevices: () => invoke<AudioDevicesSnapshot>("get_audio_devices"),
  restartVirtualDevices: () => invoke<boolean>("restart_virtual_devices"),
  listAppStreams: () => invoke<AppStreamInfo[]>("list_app_streams"),
  moveAppStream: (streamIndex: number, targetSink: string) =>
    invoke<void>("move_app_stream", { streamIndex, targetSink }),
  setAppStreamVolume: (streamIndex: number, volumePct: number) =>
    invoke<void>("set_app_stream_volume", { streamIndex, volumePct }),
  setAppStreamMute: (streamIndex: number, mute: boolean) =>
    invoke<void>("set_app_stream_mute", { streamIndex, mute }),
  setDefaultSink: (sinkName: string) => invoke<void>("set_default_sink", { sinkName }),
  setDefaultSource: (sourceName: string) => invoke<void>("set_default_source", { sourceName }),
  listPresets: () => invoke<string[]>("list_presets"),
  loadPreset: (name: string) => invoke<MixerState>("load_preset", { name }),
  savePreset: (name: string) => invoke<string[]>("save_preset", { name }),
  exportStateJson: () => invoke<string>("export_state_json"),
  importStateJson: (json: string) => invoke<MixerState>("import_state_json", { json }),

  /* Preferências de aplicação (bandeja, tema e atalhos globais) */
  getAppConfig: () => invoke<AppConfig>("get_app_config"),
  saveAppConfig: (cfg: AppConfig) => invoke<string[]>("save_app_config", { cfg }),

  /* Broadcast Pro (Botão Tosse Push-to-Mute & Calibragem Automática 5s) */
  setCoughMute: (active: boolean) => invoke<boolean>("set_cough_mute", { active }),
  startMicCalibration: (stripId: number) => invoke<void>("start_mic_calibration", { stripId }),

  /* Funções de IA de Áudio (EasySound Pro 1.2.0) */
  aiSetStripEnabled: (stripId: number, functionIdx: number, enabled: boolean) =>
    invoke<MixerState>("ai_set_strip_enabled", { stripId, functionIdx, enabled }),
  aiSetMasterEnabled: (functionIdx: number, enabled: boolean) =>
    invoke<MixerState>("ai_set_master_enabled", { functionIdx, enabled }),
  aiSetStemGains: (stripId: number, vocals: number, drums: number, bass: number, other: number) =>
    invoke<MixerState>("ai_set_stem_gains", { stripId, vocals, drums, bass, other }),
  aiSetAutoMixTarget: (stripId: number, targetDb: number) =>
    invoke<MixerState>("ai_set_auto_mix_target", { stripId, targetDb }),
  aiSetLoudnessTarget: (stripId: number, lufs: number) =>
    invoke<MixerState>("ai_set_loudness_target", { stripId, lufs }),
  aiSetAutoEqStrength: (stripId: number, strength: number) =>
    invoke<MixerState>("ai_set_auto_eq_strength", { stripId, strength }),
  aiSetAdvNoiseStrength: (stripId: number, strength: number) =>
    invoke<MixerState>("ai_set_adv_noise_strength", { stripId, strength }),
  aiSetAecDepth: (stripId: number, depthDb: number) =>
    invoke<MixerState>("ai_set_aec_depth", { stripId, depthDb }),
  aiSetMastering: (presetIdx: number, strength: number) =>
    invoke<MixerState>("ai_set_mastering", { presetIdx, strength }),
  aiSetMasterLoudnessTarget: (lufs: number) =>
    invoke<MixerState>("ai_set_master_loudness_target", { lufs }),
  aiListFunctions: () => invoke<string[]>("ai_list_functions"),

  pickAudioFile: async (): Promise<string | null> => {
    const selected = await open({
      multiple: false,
      filters: [{ name: "Audio Files", extensions: ["wav", "mp3", "flac", "ogg"] }],
    });
    return typeof selected === "string" ? selected : null;
  },

  onTelemetry: (cb: (tel: AudioTelemetry) => void): Promise<UnlistenFn> =>
    listen<AudioTelemetry>("audio-telemetry", (e) => cb(e.payload)),

  onStateSynced: (cb: (st: MixerState) => void): Promise<UnlistenFn> =>
    listen<MixerState>("state-synced", (e) => cb(e.payload)),

  onMicCalibrationDone: (cb: (res: MicCalibrationResult) => void): Promise<UnlistenFn> =>
    listen<MicCalibrationResult>("mic-calibration-done", (e) => cb(e.payload)),
};
