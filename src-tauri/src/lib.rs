mod audio;
mod config;
mod presets;
mod state;

use std::sync::Arc;
use tauri::menu::{Menu, MenuItem};
use tauri::tray::{MouseButton, MouseButtonState, TrayIconBuilder, TrayIconEvent};
use tauri::{Emitter, Manager, State};

use crate::audio::engine::AudioEngine;
use crate::audio::pulse_ctl;
use crate::audio::ai::{AiFunction, MasteringPreset};
use crate::config::{load_app_config, AppConfig};
use crate::state::{
    AppStreamInfo, AudioDevicesSnapshot, BusState, DeckConfig, FxState, MacroAction, MacroButton,
    MasterState, MixerState, SoundpadSlot, StripState,
};

struct AppRuntime {
    engine: Arc<AudioEngine>,
}

#[tauri::command]
fn get_mixer_state(rt: State<'_, AppRuntime>) -> MixerState {
    rt.engine.state.read().clone()
}

#[tauri::command]
fn update_strip(rt: State<'_, AppRuntime>, strip: StripState) -> Result<MixerState, String> {
    let device_changed;
    let snapshot;
    {
        let mut st = rt.engine.state.write();
        let id = strip.id;
        if id >= st.strips.len() {
            return Err("Invalid strip id".into());
        }
        device_changed = st.strips[id].device_name != strip.device_name;
        st.strips[id] = strip;
        snapshot = st.clone();
    }
    if device_changed {
        rt.engine.sync_device_streams();
    }
    let _ = presets::save_persisted_state(&snapshot);
    Ok(snapshot)
}

#[tauri::command]
fn update_bus(rt: State<'_, AppRuntime>, bus: BusState) -> Result<MixerState, String> {
    let device_changed;
    let snapshot;
    {
        let mut st = rt.engine.state.write();
        let id = bus.id;
        if id >= st.buses.len() {
            return Err("Invalid bus id".into());
        }
        device_changed = st.buses[id].device_name != bus.device_name;
        st.buses[id] = bus;
        snapshot = st.clone();
    }
    if device_changed {
        rt.engine.sync_device_streams();
    }
    let _ = presets::save_persisted_state(&snapshot);
    Ok(snapshot)
}

#[tauri::command]
fn update_master(rt: State<'_, AppRuntime>, master: MasterState) -> Result<MixerState, String> {
    let snapshot = {
        let mut st = rt.engine.state.write();
        st.master = master;
        st.clone()
    };
    let _ = presets::save_persisted_state(&snapshot);
    Ok(snapshot)
}

#[tauri::command]
fn update_fx(rt: State<'_, AppRuntime>, fx: FxState) -> Result<MixerState, String> {
    let snapshot = {
        let mut st = rt.engine.state.write();
        st.fx = fx;
        st.clone()
    };
    let _ = presets::save_persisted_state(&snapshot);
    Ok(snapshot)
}

#[tauri::command]
fn update_deck_config(rt: State<'_, AppRuntime>, deck: DeckConfig) -> Result<MixerState, String> {
    let snapshot = {
        let mut st = rt.engine.state.write();
        st.deck = deck;
        st.clone()
    };
    Ok(snapshot)
}

#[tauri::command]
fn deck_load_file(rt: State<'_, AppRuntime>, path: String) -> Result<(String, f32), String> {
    rt.engine.load_deck_file(&path)
}

#[tauri::command]
fn deck_transport(rt: State<'_, AppRuntime>, action: String, seek_sec: Option<f32>) -> Result<(), String> {
    let mut d = rt.engine.deck.lock();
    match action.as_str() {
        "play" => d.playing = true,
        "pause" => d.playing = false,
        "toggle" => d.playing = !d.playing,
        "stop" => {
            d.playing = false;
            d.position = 0;
        }
        "seek" => {
            if let Some(sec) = seek_sec {
                let sample = (sec.max(0.0) * 48000.0) as usize;
                let max_len = d.clip.as_ref().map(|c| c.len()).unwrap_or(0);
                d.position = sample.min(max_len);
            }
        }
        _ => {}
    }
    Ok(())
}

#[tauri::command]
fn recorder_start(rt: State<'_, AppRuntime>) -> Result<String, String> {
    let out_dir = rt.engine.state.read().recorder.output_dir.clone();
    let mut rec = rt.engine.recorder.lock();
    rec.start(&out_dir)
}

#[tauri::command]
fn recorder_stop(rt: State<'_, AppRuntime>) -> Option<String> {
    let mut rec = rt.engine.recorder.lock();
    rec.stop()
}

#[tauri::command]
fn set_recorder_bus(rt: State<'_, AppRuntime>, bus_id: usize) -> MixerState {
    let mut st = rt.engine.state.write();
    st.recorder.source_bus = bus_id.min(8);
    st.clone()
}

#[tauri::command]
fn set_monitor_bus(rt: State<'_, AppRuntime>, bus_id: usize) -> MixerState {
    let mut st = rt.engine.state.write();
    st.monitor_bus = bus_id.min(8);
    st.clone()
}

#[tauri::command]
fn trigger_soundpad(rt: State<'_, AppRuntime>, slot_id: usize) -> Result<(), String> {
    rt.engine.trigger_soundpad(slot_id)
}

#[tauri::command]
fn update_soundpad_slot(rt: State<'_, AppRuntime>, slot: SoundpadSlot) -> Result<MixerState, String> {
    let snapshot = {
        let mut st = rt.engine.state.write();
        if let Some(target) = st.soundpad.iter_mut().find(|s| s.id == slot.id) {
            *target = slot;
        }
        st.clone()
    };
    let _ = presets::save_persisted_state(&snapshot);
    Ok(snapshot)
}

#[tauri::command]
fn execute_macro(rt: State<'_, AppRuntime>, macro_id: String) -> Result<MixerState, String> {
    let actions = {
        let st = rt.engine.state.read();
        st.macros
            .iter()
            .find(|m| m.id == macro_id)
            .map(|m| m.actions.clone())
    }
    .ok_or_else(|| "Macro not found".to_string())?;

    let mut soundpad_triggers = Vec::new();
    let mut preset_to_load: Option<String> = None;

    {
        let mut st = rt.engine.state.write();
        for act in actions {
            match act {
                MacroAction::ToggleStripMute { strip } => {
                    if let Some(s) = st.strips.get_mut(strip) {
                        s.mute = !s.mute;
                    }
                }
                MacroAction::SetStripMute { strip, mute } => {
                    if let Some(s) = st.strips.get_mut(strip) {
                        s.mute = mute;
                    }
                }
                MacroAction::SetStripGain { strip, gain_db } => {
                    if let Some(s) = st.strips.get_mut(strip) {
                        s.gain_db = gain_db.clamp(-60.0, 12.0);
                    }
                }
                MacroAction::ToggleStripRoute { strip, bus } => {
                    if let Some(s) = st.strips.get_mut(strip) {
                        if bus < s.routes.len() {
                            s.routes[bus] = !s.routes[bus];
                        }
                    }
                }
                MacroAction::SetStripRoute { strip, bus, enabled } => {
                    if let Some(s) = st.strips.get_mut(strip) {
                        if bus < s.routes.len() {
                            s.routes[bus] = enabled;
                        }
                    }
                }
                MacroAction::ToggleBusMute { bus } => {
                    if let Some(b) = st.buses.get_mut(bus) {
                        b.mute = !b.mute;
                    }
                }
                MacroAction::SetReverbSend { strip, value } => {
                    if let Some(s) = st.strips.get_mut(strip) {
                        s.reverb_send = value.clamp(0.0, 10.0);
                    }
                }
                MacroAction::ToggleDucker => {
                    st.fx.ducker.enabled = !st.fx.ducker.enabled;
                }
                MacroAction::TriggerSoundpad { slot } => {
                    soundpad_triggers.push(slot);
                }
                MacroAction::LoadPreset { name } => {
                    preset_to_load = Some(name);
                }
            }
        }
    }

    for slot in soundpad_triggers {
        let _ = rt.engine.trigger_soundpad(slot);
    }

    if let Some(pname) = preset_to_load {
        let current = rt.engine.state.read().clone();
        if let Ok(loaded) = presets::load_named_preset(&pname, &current) {
            *rt.engine.state.write() = loaded;
            rt.engine.sync_device_streams();
        }
    }

    let snapshot = rt.engine.state.read().clone();
    let _ = presets::save_persisted_state(&snapshot);
    Ok(snapshot)
}

#[tauri::command]
fn save_macros(rt: State<'_, AppRuntime>, macros: Vec<MacroButton>) -> Result<MixerState, String> {
    let snapshot = {
        let mut st = rt.engine.state.write();
        st.macros = macros;
        st.clone()
    };
    let _ = presets::save_persisted_state(&snapshot);
    Ok(snapshot)
}

#[tauri::command]
fn get_audio_devices() -> AudioDevicesSnapshot {
    pulse_ctl::list_audio_devices()
}

#[tauri::command]
fn restart_virtual_devices(rt: State<'_, AppRuntime>) -> Result<bool, String> {
    rt.engine.restart_virtual_devices()
}

#[tauri::command]
fn list_app_streams() -> Vec<AppStreamInfo> {
    pulse_ctl::list_app_streams()
}

#[tauri::command]
fn move_app_stream(stream_index: u32, target_sink: String) -> Result<(), String> {
    pulse_ctl::move_app_stream(stream_index, &target_sink)
}

#[tauri::command]
fn set_app_stream_volume(stream_index: u32, volume_pct: u32) -> Result<(), String> {
    pulse_ctl::set_app_stream_volume(stream_index, volume_pct)
}

#[tauri::command]
fn set_app_stream_mute(stream_index: u32, mute: bool) -> Result<(), String> {
    pulse_ctl::set_app_stream_mute(stream_index, mute)
}

#[tauri::command]
fn set_default_sink(sink_name: String) -> Result<(), String> {
    pulse_ctl::set_system_default_sink(&sink_name)
}

#[tauri::command]
fn set_default_source(source_name: String) -> Result<(), String> {
    pulse_ctl::set_system_default_source(&source_name)
}

#[tauri::command]
fn list_presets() -> Vec<String> {
    presets::list_presets()
}

#[tauri::command]
fn load_preset(rt: State<'_, AppRuntime>, name: String) -> Result<MixerState, String> {
    let current = rt.engine.state.read().clone();
    let loaded = presets::load_named_preset(&name, &current)?;
    *rt.engine.state.write() = loaded.clone();
    rt.engine.sync_device_streams();
    let _ = presets::save_persisted_state(&loaded);
    Ok(loaded)
}

#[tauri::command]
fn save_preset(rt: State<'_, AppRuntime>, name: String) -> Result<Vec<String>, String> {
    let snapshot = {
        let mut st = rt.engine.state.write();
        st.active_preset = name.clone();
        st.clone()
    };
    presets::save_named_preset(&name, &snapshot)?;
    let _ = presets::save_persisted_state(&snapshot);
    Ok(presets::list_presets())
}

#[tauri::command]
fn export_state_json(rt: State<'_, AppRuntime>) -> Result<String, String> {
    let st = rt.engine.state.read().clone();
    serde_json::to_string_pretty(&st).map_err(|e| e.to_string())
}

#[tauri::command]
fn import_state_json(rt: State<'_, AppRuntime>, json: String) -> Result<MixerState, String> {
    let imported: MixerState = serde_json::from_str(&json).map_err(|e| format!("Invalid preset JSON: {}", e))?;
    if imported.strips.len() != 8 || imported.buses.len() != 8 {
        return Err("Preset must contain 8 strips and 8 buses".into());
    }
    *rt.engine.state.write() = imported.clone();
    rt.engine.sync_device_streams();
    let _ = presets::save_persisted_state(&imported);
    Ok(imported)
}

/// Retorna as preferências de aplicação (bandeja, tema, etc.).
#[tauri::command]
fn get_app_config() -> AppConfig {
    load_app_config()
}

/// Persiste as preferências de aplicação (iniciar na bandeja, minimizar para bandeja, tema).
#[tauri::command]
fn save_app_config(rt: State<'_, AppRuntime>, cfg: AppConfig) -> Result<(), String> {
    let _ = rt; // mantido para assinatura consistente com outros comandos de estado
    crate::config::save_app_config(&cfg)?;
    Ok(())
}

// ========================================================================
// AI audio control commands (EasySound Pro 1.1.0)
// ========================================================================

#[tauri::command]
fn ai_set_strip_enabled(
    rt: State<'_, AppRuntime>,
    strip_id: usize,
    function_idx: usize,
    enabled: bool,
) -> Result<MixerState, String> {
    if strip_id >= 8 || function_idx >= AiFunction::COUNT {
        return Err("Invalid strip or AI function index".into());
    }
    let snapshot = {
        let mut st = rt.engine.state.write();
        if let Some(s) = st.strips.get_mut(strip_id) {
            s.ai.enabled[function_idx] = enabled;
        } else {
            return Err("Strip not found".into());
        }
        st.clone()
    };
    let _ = presets::save_persisted_state(&snapshot);
    Ok(snapshot)
}

#[tauri::command]
fn ai_set_stem_gains(
    rt: State<'_, AppRuntime>,
    strip_id: usize,
    vocals: f32,
    drums: f32,
    bass: f32,
    other: f32,
) -> Result<MixerState, String> {
    if strip_id >= 8 {
        return Err("Invalid strip id".into());
    }
    let snapshot = {
        let mut st = rt.engine.state.write();
        if let Some(s) = st.strips.get_mut(strip_id) {
            s.ai.stem_vocal_gain = vocals.clamp(0.0, 2.0);
            s.ai.stem_drums_gain = drums.clamp(0.0, 2.0);
            s.ai.stem_bass_gain = bass.clamp(0.0, 2.0);
            s.ai.stem_other_gain = other.clamp(0.0, 2.0);
        } else {
            return Err("Strip not found".into());
        }
        st.clone()
    };
    let _ = presets::save_persisted_state(&snapshot);
    Ok(snapshot)
}

#[tauri::command]
fn ai_set_auto_mix_target(
    rt: State<'_, AppRuntime>,
    strip_id: usize,
    target_db: f32,
) -> Result<MixerState, String> {
    if strip_id >= 8 {
        return Err("Invalid strip id".into());
    }
    let snapshot = {
        let mut st = rt.engine.state.write();
        if let Some(s) = st.strips.get_mut(strip_id) {
            s.ai.auto_mix_target_db = target_db.clamp(-48.0, 0.0);
        } else {
            return Err("Strip not found".into());
        }
        st.clone()
    };
    let _ = presets::save_persisted_state(&snapshot);
    Ok(snapshot)
}

#[tauri::command]
fn ai_set_loudness_target(
    rt: State<'_, AppRuntime>,
    strip_id: usize,
    lufs: f32,
) -> Result<MixerState, String> {
    if strip_id >= 8 {
        return Err("Invalid strip id".into());
    }
    let snapshot = {
        let mut st = rt.engine.state.write();
        if let Some(s) = st.strips.get_mut(strip_id) {
            s.ai.loudness_target_lufs = lufs.clamp(-40.0, -5.0);
        } else {
            return Err("Strip not found".into());
        }
        st.clone()
    };
    let _ = presets::save_persisted_state(&snapshot);
    Ok(snapshot)
}

#[tauri::command]
fn ai_set_auto_eq_strength(rt: State<'_, AppRuntime>, strip_id: usize, strength: f32) -> Result<MixerState, String> {
    if strip_id >= 8 {
        return Err("Invalid strip id".into());
    }
    let snapshot = {
        let mut st = rt.engine.state.write();
        if let Some(s) = st.strips.get_mut(strip_id) {
            s.ai.auto_eq_strength = strength.clamp(0.0, 1.0);
        } else {
            return Err("Strip not found".into());
        }
        st.clone()
    };
    let _ = presets::save_persisted_state(&snapshot);
    Ok(snapshot)
}

#[tauri::command]
fn ai_set_adv_noise_strength(rt: State<'_, AppRuntime>, strip_id: usize, strength: f32) -> Result<MixerState, String> {
    if strip_id >= 8 {
        return Err("Invalid strip id".into());
    }
    let snapshot = {
        let mut st = rt.engine.state.write();
        if let Some(s) = st.strips.get_mut(strip_id) {
            s.ai.adv_noise_strength = strength.clamp(0.0, 1.0);
        } else {
            return Err("Strip not found".into());
        }
        st.clone()
    };
    let _ = presets::save_persisted_state(&snapshot);
    Ok(snapshot)
}

#[tauri::command]
fn ai_set_aec_depth(rt: State<'_, AppRuntime>, strip_id: usize, depth_db: f32) -> Result<MixerState, String> {
    if strip_id >= 8 {
        return Err("Invalid strip id".into());
    }
    let snapshot = {
        let mut st = rt.engine.state.write();
        if let Some(s) = st.strips.get_mut(strip_id) {
            s.ai.aec_depth_db = depth_db.clamp(-48.0, -6.0);
        } else {
            return Err("Strip not found".into());
        }
        st.clone()
    };
    let _ = presets::save_persisted_state(&snapshot);
    Ok(snapshot)
}

#[tauri::command]
fn ai_set_master_enabled(
    rt: State<'_, AppRuntime>,
    function_idx: usize,
    enabled: bool,
) -> Result<MixerState, String> {
    if function_idx >= AiFunction::COUNT {
        return Err("Invalid AI function index".into());
    }
    let snapshot = {
        let mut st = rt.engine.state.write();
        st.master.ai.enabled[function_idx] = enabled;
        st.clone()
    };
    let _ = presets::save_persisted_state(&snapshot);
    Ok(snapshot)
}

#[tauri::command]
fn ai_set_mastering(
    rt: State<'_, AppRuntime>,
    preset_idx: usize,
    strength: f32,
) -> Result<MixerState, String> {
    let preset = match preset_idx {
        0 => MasteringPreset::Streaming,
        1 => MasteringPreset::Broadcast,
        2 => MasteringPreset::Cd,
        3 => MasteringPreset::Loud,
        _ => return Err("Invalid mastering preset index".into()),
    };
    let snapshot = {
        let mut st = rt.engine.state.write();
        st.master.ai.mastering_preset = preset;
        st.master.ai.mastering_strength = strength.clamp(0.0, 1.0);
        st.clone()
    };
    let _ = presets::save_persisted_state(&snapshot);
    Ok(snapshot)
}

#[tauri::command]
fn ai_set_master_loudness_target(rt: State<'_, AppRuntime>, lufs: f32) -> Result<MixerState, String> {
    let snapshot = {
        let mut st = rt.engine.state.write();
        st.master.ai.loudness_target_lufs = lufs.clamp(-40.0, -5.0);
        st.clone()
    };
    let _ = presets::save_persisted_state(&snapshot);
    Ok(snapshot)
}

#[tauri::command]
fn ai_list_functions() -> Vec<String> {
    AiFunction::all().iter().map(|f| f.name().to_string()).collect()
}

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    env_logger::init();
    let initial_state = presets::load_persisted_state();
    let app_cfg = load_app_config();
    let engine = Arc::new(AudioEngine::new(initial_state));
    let engine_for_setup = Arc::clone(&engine);
    let engine_for_exit = Arc::clone(&engine);

    tauri::Builder::default()
        .plugin(tauri_plugin_dialog::init())
        .plugin(tauri_plugin_fs::init())
        .manage(AppRuntime { engine })
        .setup(move |app| {
            let handle = app.handle().clone();
            engine_for_setup.start(handle.clone());

            // Quando "Iniciar na bandeja" está ativo, a janela principal começa escondida
            // e só é acessível pelo ícone da bandeja do sistema.
            if app_cfg.start_in_tray {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.hide();
                }
            }

            // Build System Tray
            let show_item = MenuItem::with_id(app, "show", "Abrir EasySound Pro", true, None::<&str>)?;
            let mute_master = MenuItem::with_id(app, "mute_master", "Mutar Saída MASTER", true, None::<&str>)?;
            let mute_mic = MenuItem::with_id(app, "mute_mic", "Mutar Microfone (IN 1)", true, None::<&str>)?;
            let quit_item = MenuItem::with_id(app, "quit", "Sair do EasySound Pro", true, None::<&str>)?;
            let menu = Menu::with_items(app, &[&show_item, &mute_master, &mute_mic, &quit_item])?;

            let eng_tray = Arc::clone(&engine_for_setup);
            let _tray = TrayIconBuilder::new()
                .icon(app.default_window_icon().unwrap().clone())
                .tooltip("EasySound Pro — Digital Audio Console")
                .menu(&menu)
                .on_menu_event(move |app_h, event| match event.id.as_ref() {
                    "show" => {
                        if let Some(w) = app_h.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                    "mute_master" => {
                        let st = {
                            let mut s = eng_tray.state.write();
                            s.master.mute = !s.master.mute;
                            s.clone()
                        };
                        let _ = app_h.emit("state-synced", &st);
                    }
                    "mute_mic" => {
                        let st = {
                            let mut s = eng_tray.state.write();
                            s.strips[0].mute = !s.strips[0].mute;
                            s.clone()
                        };
                        let _ = app_h.emit("state-synced", &st);
                    }
                    "quit" => {
                        eng_tray.shutdown();
                        app_h.exit(0);
                    }
                    _ => {}
                })
                .on_tray_icon_event(|tray, event| {
                    if let TrayIconEvent::Click {
                        button: MouseButton::Left,
                        button_state: MouseButtonState::Up,
                        ..
                    } = event
                    {
                        let app_h = tray.app_handle();
                        if let Some(w) = app_h.get_webview_window("main") {
                            let _ = w.show();
                            let _ = w.set_focus();
                        }
                    }
                })
                .build(app)?;

            Ok(())
        })
        .on_window_event(move |window, event| {
            // Comportamento ao clicar em "X": esconde para bandeja ou encerra,
            // conforme a preferência "Minimizar para bandeja ao fechar".
            if let tauri::WindowEvent::CloseRequested { api, .. } = event {
                if window.label() == "main" {
                    let cfg = load_app_config();
                    if cfg.minimize_to_tray {
                        api.prevent_close();
                        let _ = window.hide();
                    }
                    // Quando minimize_to_tray == false, deixa o close prosseguir (encerra o app).
                }
            }
        })
        .invoke_handler(tauri::generate_handler![
            get_mixer_state,
            update_strip,
            update_bus,
            update_master,
            update_fx,
            update_deck_config,
            deck_load_file,
            deck_transport,
            recorder_start,
            recorder_stop,
            set_recorder_bus,
            set_monitor_bus,
            trigger_soundpad,
            update_soundpad_slot,
            execute_macro,
            save_macros,
            get_audio_devices,
            restart_virtual_devices,
            list_app_streams,
            move_app_stream,
            set_app_stream_volume,
            set_app_stream_mute,
            set_default_sink,
            set_default_source,
            list_presets,
            load_preset,
            save_preset,
            export_state_json,
            import_state_json,
            get_app_config,
            save_app_config,
            ai_set_strip_enabled,
            ai_set_master_enabled,
            ai_set_stem_gains,
            ai_set_auto_mix_target,
            ai_set_loudness_target,
            ai_set_auto_eq_strength,
            ai_set_adv_noise_strength,
            ai_set_aec_depth,
            ai_set_mastering,
            ai_set_master_loudness_target,
            ai_list_functions,
        ])
        .build(tauri::generate_context!())
        .expect("Error while building EasySound Pro")
        .run(move |_app_handle, event| {
            if let tauri::RunEvent::Exit = event {
                engine_for_exit.shutdown();
            }
        });
}
