use std::path::PathBuf;
use std::process::Command;
use serde_json::Value;
use crate::state::{AppStreamInfo, AudioDeviceInfo, AudioDevicesSnapshot};

/// Virtual Sinks (aparecem APENAS em "Saída" do Linux — tudo que sai dos apps entra no EasySound)
pub const VIRTUAL_SINKS: [(&str, &str); 4] = [
    ("easysound_vaio", "EasySound VAIO (Saída Principal)"),
    ("easysound_aux", "EasySound AUX (Saída Comms)"),
    ("easysound_vaio3", "EasySound VAIO3 (Saída Web / Música)"),
    ("easysound_game", "EasySound GAME (Saída Jogos)"),
];

/// Virtual Microphones via module-pipe-source (aparecem APENAS em "Entrada" / Microfones — ZERO poluição em "Saída"!)
pub const VIRTUAL_MICS: [(&str, &str, &str); 3] = [
    ("b1", "easysound_b1", "EasySound Mic B1 (Voz / Microfone)"),
    ("b2", "easysound_b2", "EasySound Mic B2 (OBS Studio Mix)"),
    ("b3", "easysound_b3", "EasySound Mic B3 (Gravação / Extra)"),
];

pub fn virtual_mic_pipe_path(tag: &str) -> PathBuf {
    let base = std::env::var("XDG_RUNTIME_DIR")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("/tmp"));
    base.join(format!("easysound_{}.pcm", tag))
}

pub struct VirtualDeviceManager {
    loaded_module_ids: Vec<String>,
}

impl Default for VirtualDeviceManager {
    fn default() -> Self {
        Self { loaded_module_ids: Vec::new() }
    }
}

impl VirtualDeviceManager {
    pub fn ensure_virtual_devices(&mut self) -> Result<bool, String> {
        // Remove any legacy EasySound_Internal_B* null-sinks if left over from an older version
        self.remove_legacy_internal_b_sinks();

        let existing_sinks = list_short_names("sinks");
        let existing_sources = list_short_names("sources");

        // 1. Create VAIO, AUX, VAIO3 virtual output sinks (appear cleanly under OS "Saída")
        for (sink_name, desc) in VIRTUAL_SINKS {
            if !existing_sinks.iter().any(|s| s == sink_name) {
                let prop = format!("sink_properties=\"device.description='{}'\"", desc);
                let out = Command::new("pactl")
                    .args([
                        "load-module",
                        "module-null-sink",
                        &format!("sink_name={}", sink_name),
                        "rate=48000",
                        "channels=2",
                        "channel_map=front-left,front-right",
                        &prop,
                    ])
                    .output()
                    .map_err(|e| format!("Failed to run pactl: {}", e))?;
                if out.status.success() {
                    let id = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if !id.is_empty() {
                        self.loaded_module_ids.push(id);
                    }
                }
            }
        }

        // 2. Create B1, B2, B3 pure Virtual Microphones (appear ONLY under OS "Entrada", NEVER in "Saída"!)
        for (tag, source_name, desc) in VIRTUAL_MICS {
            let pipe_path = virtual_mic_pipe_path(tag);
            if !existing_sources.iter().any(|s| s == source_name) {
                let _ = std::fs::remove_file(&pipe_path);
                let prop = format!("source_properties=\"device.description='{}'\"", desc);
                let out = Command::new("pactl")
                    .args([
                        "load-module",
                        "module-pipe-source",
                        &format!("source_name={}", source_name),
                        &format!("file={}", pipe_path.to_string_lossy()),
                        "rate=48000",
                        "channels=2",
                        "format=float32le",
                        &prop,
                    ])
                    .output()
                    .map_err(|e| format!("Failed to run pactl pipe-source: {}", e))?;
                if out.status.success() {
                    let id = String::from_utf8_lossy(&out.stdout).trim().to_string();
                    if !id.is_empty() {
                        self.loaded_module_ids.push(id);
                    }
                }
            }
        }

        Ok(self.are_virtual_devices_ready())
    }

    fn remove_legacy_internal_b_sinks(&self) {
        if let Ok(out) = Command::new("pactl").args(["list", "short", "modules"]).output() {
            let ids: Vec<String> = String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter(|line| {
                    line.contains("easysound_b1_sink")
                        || line.contains("easysound_b2_sink")
                        || line.contains("easysound_b3_sink")
                })
                .filter_map(|line| line.split('\t').next().map(|s| s.trim().to_string()))
                .collect();
            for id in ids.into_iter().rev() {
                let _ = Command::new("pactl").args(["unload-module", &id]).output();
            }
        }
    }

    pub fn are_virtual_devices_ready(&self) -> bool {
        let sinks = list_short_names("sinks");
        let sources = list_short_names("sources");
        VIRTUAL_SINKS.iter().all(|(s, _)| sinks.iter().any(|x| x == s))
            && VIRTUAL_MICS.iter().all(|(_, src, _)| sources.iter().any(|x| x == src))
    }

    pub fn cleanup_virtual_devices(&mut self) {
        for id in self.loaded_module_ids.drain(..).rev() {
            let _ = Command::new("pactl").args(["unload-module", &id]).output();
        }
        if let Ok(out) = Command::new("pactl").args(["list", "short", "modules"]).output() {
            let ids: Vec<String> = String::from_utf8_lossy(&out.stdout)
                .lines()
                .filter(|line| line.contains("easysound_"))
                .filter_map(|line| line.split('\t').next().map(|s| s.trim().to_string()))
                .collect();
            for id in ids.into_iter().rev() {
                let _ = Command::new("pactl").args(["unload-module", &id]).output();
            }
        }
        for (tag, _, _) in VIRTUAL_MICS {
            let _ = std::fs::remove_file(virtual_mic_pipe_path(tag));
        }
    }
}

impl Drop for VirtualDeviceManager {
    fn drop(&mut self) {
        self.cleanup_virtual_devices();
    }
}

fn list_short_names(kind: &str) -> Vec<String> {
    let out = match Command::new("pactl").args(["list", "short", kind]).output() {
        Ok(o) if o.status.success() => o,
        _ => return Vec::new(),
    };
    String::from_utf8_lossy(&out.stdout)
        .lines()
        .filter_map(|line| line.split('\t').nth(1).map(|s| s.trim().to_string()))
        .collect()
}

pub fn get_server_info() -> (String, String, String) {
    let out = match Command::new("pactl").arg("info").output() {
        Ok(o) if o.status.success() => o,
        _ => return ("Unknown".into(), String::new(), String::new()),
    };
    let text = String::from_utf8_lossy(&out.stdout);
    let mut server = "PulseAudio / PipeWire".to_string();
    let mut def_sink = String::new();
    let mut def_source = String::new();
    for line in text.lines() {
        if let Some(v) = line.strip_prefix("Server Name:") {
            server = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("Default Sink:") {
            def_sink = v.trim().to_string();
        } else if let Some(v) = line.strip_prefix("Default Source:") {
            def_source = v.trim().to_string();
        }
    }
    (server, def_sink, def_source)
}

pub fn list_audio_devices() -> AudioDevicesSnapshot {
    let (server_name, def_sink, def_source) = get_server_info();
    let output_devices = parse_pactl_devices("sinks", &def_sink, false);
    let input_devices = parse_pactl_devices("sources", &def_source, true);

    let all_sinks = list_short_names("sinks");
    let all_sources = list_short_names("sources");
    let virtual_devices_ready = VIRTUAL_SINKS.iter().all(|(s, _)| all_sinks.iter().any(|x| x == s))
        && VIRTUAL_MICS.iter().all(|(_, src, _)| all_sources.iter().any(|x| x == src));

    AudioDevicesSnapshot {
        input_devices,
        output_devices,
        virtual_devices_ready,
        server_name,
    }
}

fn parse_pactl_devices(kind: &str, default_name: &str, is_source: bool) -> Vec<AudioDeviceInfo> {
    let out = match Command::new("pactl").args(["-f", "json", "list", kind]).output() {
        Ok(o) if o.status.success() => o,
        _ => return Vec::new(),
    };
    let parsed: Value = match serde_json::from_slice(&out.stdout) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let arr = match parsed.as_array() {
        Some(a) => a,
        None => return Vec::new(),
    };

    let mut result = Vec::new();
    for item in arr {
        let name = item.get("name").and_then(|v| v.as_str()).unwrap_or("").to_string();
        if name.is_empty() {
            continue;
        }
        if is_source && name.ends_with(".monitor") {
            continue;
        }
        let is_easysound = name.starts_with("easysound_");
        let description = item
            .get("description")
            .and_then(|v| v.as_str())
            .unwrap_or(&name)
            .to_string();
        let sample_spec = item.get("sample_specification").and_then(|v| v.as_str()).unwrap_or("");
        let (channels, sample_rate) = parse_sample_spec(sample_spec);

        result.push(AudioDeviceInfo {
            is_default: name == default_name,
            name,
            description,
            is_easysound,
            channels,
            sample_rate,
        });
    }
    result
}

fn parse_sample_spec(spec: &str) -> (u32, u32) {
    let mut ch = 2;
    let mut sr = 48000;
    for tok in spec.split_whitespace() {
        if let Some(c) = tok.strip_suffix("ch") {
            if let Ok(v) = c.parse::<u32>() { ch = v; }
        } else if let Some(h) = tok.strip_suffix("Hz") {
            if let Ok(v) = h.parse::<u32>() { sr = v; }
        }
    }
    (ch, sr)
}

pub fn list_app_streams() -> Vec<AppStreamInfo> {
    let mut sink_map = std::collections::HashMap::<u32, String>::new();
    if let Ok(out) = Command::new("pactl").args(["list", "short", "sinks"]).output() {
        for line in String::from_utf8_lossy(&out.stdout).lines() {
            let mut parts = line.split('\t');
            if let (Some(idx_s), Some(name)) = (parts.next(), parts.next()) {
                if let Ok(idx) = idx_s.trim().parse::<u32>() {
                    sink_map.insert(idx, name.trim().to_string());
                }
            }
        }
    }

    let out = match Command::new("pactl").args(["-f", "json", "list", "sink-inputs"]).output() {
        Ok(o) if o.status.success() => o,
        _ => return Vec::new(),
    };
    let parsed: Value = match serde_json::from_slice(&out.stdout) {
        Ok(v) => v,
        Err(_) => return Vec::new(),
    };
    let arr = match parsed.as_array() {
        Some(a) => a,
        None => return Vec::new(),
    };

    let mut streams = Vec::new();
    for item in arr {
        let index = item.get("index").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let props = item.get("properties");
        let app_name = props
            .and_then(|p| p.get("application.name"))
            .and_then(|v| v.as_str())
            .unwrap_or("Unknown App")
            .to_string();
        if app_name.starts_with("EasySound") {
            continue;
        }
        let media_name = props
            .and_then(|p| p.get("media.name"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let binary = props
            .and_then(|p| p.get("application.process.binary"))
            .and_then(|v| v.as_str())
            .unwrap_or("")
            .to_string();
        let sink_index = item.get("sink").and_then(|v| v.as_u64()).unwrap_or(0) as u32;
        let sink_name = sink_map.get(&sink_index).cloned().unwrap_or_default();
        let muted = item.get("mute").and_then(|v| v.as_bool()).unwrap_or(false);

        let mut volume_pct = 100_u32;
        if let Some(vol_obj) = item.get("volume").and_then(|v| v.as_object()) {
            if let Some(first_ch) = vol_obj.values().next() {
                if let Some(pct_str) = first_ch.get("value_percent").and_then(|v| v.as_str()) {
                    if let Ok(p) = pct_str.trim().trim_end_matches('%').parse::<u32>() {
                        volume_pct = p;
                    }
                }
            }
        }

        streams.push(AppStreamInfo {
            index,
            app_name,
            media_name,
            binary,
            sink_index,
            sink_name,
            volume_pct,
            muted,
        });
    }
    streams
}

pub fn move_app_stream(stream_index: u32, target_sink: &str) -> Result<(), String> {
    let out = Command::new("pactl")
        .args(["move-sink-input", &stream_index.to_string(), target_sink])
        .output()
        .map_err(|e| format!("Failed to move stream: {}", e))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).to_string());
    }
    Ok(())
}

pub fn set_app_stream_volume(stream_index: u32, volume_pct: u32) -> Result<(), String> {
    let clamped = volume_pct.min(150);
    let out = Command::new("pactl")
        .args(["set-sink-input-volume", &stream_index.to_string(), &format!("{}%", clamped)])
        .output()
        .map_err(|e| format!("Failed to set app volume: {}", e))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).to_string());
    }
    Ok(())
}

pub fn set_app_stream_mute(stream_index: u32, mute: bool) -> Result<(), String> {
    let val = if mute { "1" } else { "0" };
    let out = Command::new("pactl")
        .args(["set-sink-input-mute", &stream_index.to_string(), val])
        .output()
        .map_err(|e| format!("Failed to mute app stream: {}", e))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).to_string());
    }
    Ok(())
}

pub fn set_system_default_sink(sink_name: &str) -> Result<(), String> {
    let out = Command::new("pactl")
        .args(["set-default-sink", sink_name])
        .output()
        .map_err(|e| format!("Failed to set default sink: {}", e))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).to_string());
    }
    Ok(())
}

pub fn set_system_default_source(source_name: &str) -> Result<(), String> {
    let out = Command::new("pactl")
        .args(["set-default-source", source_name])
        .output()
        .map_err(|e| format!("Failed to set default source: {}", e))?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr).to_string());
    }
    Ok(())
}
