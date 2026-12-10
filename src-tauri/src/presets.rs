use std::fs;
use std::path::PathBuf;
use crate::state::MixerState;

pub fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("easysound")
}

pub fn presets_dir() -> PathBuf {
    config_dir().join("presets")
}

pub fn state_file_path() -> PathBuf {
    config_dir().join("state.json")
}

pub fn load_persisted_state() -> MixerState {
    let path = state_file_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(st) = serde_json::from_str::<MixerState>(&raw) {
            if st.strips.len() == 8 && st.buses.len() == 8 {
                return st;
            }
        }
    }
    MixerState::default()
}

pub fn save_persisted_state(state: &MixerState) -> Result<(), String> {
    let dir = config_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create config dir: {}", e))?;
    let json = serde_json::to_string_pretty(state)
        .map_err(|e| format!("Failed to serialize state: {}", e))?;
    fs::write(state_file_path(), json).map_err(|e| format!("Failed to write state: {}", e))?;
    Ok(())
}

pub fn list_presets() -> Vec<String> {
    let mut names = vec![
        "OBS Studio Pro".to_string(),
        "Default Studio".to_string(),
        "Pro Streaming & Gaming".to_string(),
        "Broadcast Podcast".to_string(),
        "Music Mastering".to_string(),
    ];
    if let Ok(entries) = fs::read_dir(presets_dir()) {
        for entry in entries.flatten() {
            if let Some(stem) = entry.path().file_stem().and_then(|s| s.to_str()) {
                let s = stem.to_string();
                if !names.contains(&s) {
                    names.push(s);
                }
            }
        }
    }
    names
}

pub fn save_named_preset(name: &str, state: &MixerState) -> Result<(), String> {
    let safe_name: String = name
        .chars()
        .filter(|c| c.is_alphanumeric() || *c == ' ' || *c == '-' || *c == '_')
        .collect();
    if safe_name.trim().is_empty() {
        return Err("Invalid preset name".into());
    }
    let dir = presets_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Cannot create presets dir: {}", e))?;
    let mut clone = state.clone();
    clone.active_preset = safe_name.clone();
    let json = serde_json::to_string_pretty(&clone).map_err(|e| e.to_string())?;
    fs::write(dir.join(format!("{}.json", safe_name)), json).map_err(|e| e.to_string())?;
    Ok(())
}

pub fn load_named_preset(name: &str, current: &MixerState) -> Result<MixerState, String> {
    // Check user-saved presets first
    let file_path = presets_dir().join(format!("{}.json", name));
    if file_path.exists() {
        let raw = fs::read_to_string(&file_path).map_err(|e| e.to_string())?;
        let mut st: MixerState = serde_json::from_str(&raw).map_err(|e| e.to_string())?;
        // Preserve current physical device assignments if missing
        for i in 0..5 {
            if st.strips[i].device_name.is_none() {
                st.strips[i].device_name = current.strips[i].device_name.clone();
            }
            if st.buses[i].device_name.is_none() {
                st.buses[i].device_name = current.buses[i].device_name.clone();
            }
        }
        st.active_preset = name.to_string();
        return Ok(st);
    }

    // Built-in factory studio presets (preserving hardware device selections!)
    let mut st = MixerState::default();
    for i in 0..5 {
        st.strips[i].device_name = current.strips[i].device_name.clone();
        st.buses[i].device_name = current.buses[i].device_name.clone();
    }
    st.active_preset = name.to_string();

    match name {
        "OBS Studio Pro" => {
            st.strips[0].name = "Microfone".into();
            st.strips[0].rnnoise_enabled = true;
            st.strips[0].rnnoise_mix = 1.0;
            st.strips[0].hpf_hz = 85.0;
            st.strips[0].compressor = 3.2;
            st.strips[0].gate = 1.5;
            st.strips[0].routes = [false, false, false, false, false, true, true, false]; // B1 (Voz limpa) + B2 (OBS Mix)

            st.strips[5].name = "Som do PC".into();
            st.strips[5].routes = [true, false, false, false, false, false, true, false]; // A1 + B2 (OBS)

            st.strips[6].name = "Discord / Chat".into();
            st.strips[6].routes = [true, false, false, false, false, false, true, false]; // A1 + B2 (OBS)

            st.strips[7].name = "Música".into();
            st.strips[7].gain_db = -6.0;
            st.strips[7].routes = [true, false, false, false, false, false, false, false]; // A1 apenas (seguro contra DMCA)
            st.strips[7].duck_enable = true;

            st.master.include_mic_in_master = false;
            st.master.send_master_to_obs = true;
            st.fx.ducker.enabled = true;
            st.fx.ducker.threshold_db = -28.0;
            st.fx.ducker.duck_depth_db = -12.0;
        }
        "Pro Streaming & Gaming" => {
            st.strips[0].name = "Broadcast Mic".into();
            st.strips[0].hpf_hz = 85.0;
            st.strips[0].compressor = 4.2;
            st.strips[0].gate = 2.8;
            st.strips[0].denoiser = 2.0;
            st.strips[0].pan_x = 0.15;
            st.strips[0].pan_y = 0.25;
            st.strips[0].routes = [false, false, false, false, false, true, true, false]; // B1 + B2

            st.strips[5].name = "VAIO Game".into();
            st.strips[5].routes = [true, false, false, false, false, false, true, false]; // A1 + B2
            st.strips[5].duck_enable = false;

            st.strips[6].name = "AUX Discord".into();
            st.strips[6].routes = [true, false, false, false, false, false, true, false]; // A1 + B2

            st.strips[7].name = "VAIO3 Spotify".into();
            st.strips[7].gain_db = -6.0;
            st.strips[7].routes = [true, false, false, false, false, false, false, false]; // A1 only (DMCA-safe!)
            st.strips[7].duck_enable = true;

            st.fx.ducker.enabled = true;
            st.fx.ducker.threshold_db = -26.0;
            st.fx.ducker.duck_depth_db = -12.0;

            st.buses[5].eq_enabled = true;
            st.buses[5].eq_bands = [-4.0, -3.0, 1.5, 2.5, 1.0, -1.5, -2.0, 0.0, 0.5, 1.5, 2.5, 3.0, 2.5, 2.0, 1.0];
        }
        "Broadcast Podcast" => {
            st.strips[0].name = "Host Mic".into();
            st.strips[0].hpf_hz = 95.0;
            st.strips[0].compressor = 5.5;
            st.strips[0].gate = 3.2;
            st.strips[0].denoiser = 2.5;
            st.strips[0].eq_low = 2.0;
            st.strips[0].eq_high = 2.5;
            st.strips[0].routes = [false, false, false, false, false, true, true, true];

            st.strips[1].name = "Co-Host Mic".into();
            st.strips[1].hpf_hz = 95.0;
            st.strips[1].compressor = 5.0;
            st.strips[1].gate = 3.0;
            st.strips[1].routes = [true, false, false, false, false, true, true, true];

            st.strips[7].name = "VAIO3 Bed Music".into();
            st.strips[7].gain_db = -14.0;
            st.strips[7].duck_enable = true;
            st.strips[7].routes = [true, false, false, false, false, false, true, true];

            st.fx.ducker.enabled = true;
            st.fx.ducker.duck_depth_db = -16.0;
            st.recorder.source_bus = 7; // Record Bus B3
        }
        "Music Mastering" => {
            st.strips[0].compressor = 0.0;
            st.strips[0].gate = 0.0;
            st.strips[0].hpf_hz = 0.0;
            st.strips[5].routes = [true, true, false, false, false, false, false, false];
            st.buses[0].eq_enabled = true;
            st.buses[0].eq_bands = [0.5, 1.0, 1.5, 1.0, 0.0, -0.5, -0.5, 0.0, 0.5, 0.5, 1.0, 1.5, 2.0, 2.0, 1.5];
            st.fx.reverb.room_size = 0.72;
            st.fx.reverb.damping = 0.35;
        }
        _ => {}
    }

    Ok(st)
}
