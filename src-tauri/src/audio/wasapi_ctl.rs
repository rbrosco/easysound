use std::path::PathBuf;
use cpal::traits::{DeviceTrait, HostTrait};
use crate::state::{AppStreamInfo, AudioDeviceInfo, AudioDevicesSnapshot};

#[derive(Default)]
pub struct VirtualDeviceManager;

impl VirtualDeviceManager {
    pub fn ensure_virtual_devices(&mut self) -> Result<bool, String> {
        Ok(self.are_virtual_devices_ready())
    }

    pub fn are_virtual_devices_ready(&self) -> bool {
        let host = cpal::default_host();
        if let Ok(mut devs) = host.output_devices() {
            devs.any(|d| {
                d.name()
                    .map(|n| {
                        let lo = n.to_lowercase();
                        lo.contains("cable")
                            || lo.contains("virtual")
                            || lo.contains("voicemeeter")
                            || lo.contains("blackhole")
                            || lo.contains("loopback")
                            || lo.contains("soundflower")
                    })
                    .unwrap_or(false)
            })
        } else {
            false
        }
    }

    pub fn cleanup_virtual_devices(&mut self) {}
}

pub fn virtual_mic_pipe_path(tag: &str) -> PathBuf {
    std::env::temp_dir().join(format!("easysound_{}.pcm", tag))
}

pub fn list_audio_devices() -> AudioDevicesSnapshot {
    let host = cpal::default_host();
    let default_in = host.default_input_device().and_then(|d| d.name().ok()).unwrap_or_default();
    let default_out = host.default_output_device().and_then(|d| d.name().ok()).unwrap_or_default();

    let mut input_devices = Vec::new();
    if let Ok(devs) = host.input_devices() {
        for dev in devs {
            if let Ok(name) = dev.name() {
                let (channels, sample_rate) = dev
                    .default_input_config()
                    .map(|c| (c.channels() as u32, c.sample_rate().0))
                    .unwrap_or((2, 48000));
                input_devices.push(AudioDeviceInfo {
                    is_default: name == default_in,
                    description: name.clone(),
                    name,
                    is_easysound: false,
                    channels,
                    sample_rate,
                });
            }
        }
    }

    let mut output_devices = Vec::new();
    if let Ok(devs) = host.output_devices() {
        for dev in devs {
            if let Ok(name) = dev.name() {
                let (channels, sample_rate) = dev
                    .default_output_config()
                    .map(|c| (c.channels() as u32, c.sample_rate().0))
                    .unwrap_or((2, 48000));
                output_devices.push(AudioDeviceInfo {
                    is_default: name == default_out,
                    description: name.clone(),
                    name,
                    is_easysound: false,
                    channels,
                    sample_rate,
                });
            }
        }
    }

    let virtual_devices_ready = output_devices.iter().any(|d| {
        let lo = d.name.to_lowercase();
        lo.contains("cable")
            || lo.contains("virtual")
            || lo.contains("blackhole")
            || lo.contains("loopback")
            || lo.contains("soundflower")
    });

    #[cfg(target_os = "macos")]
    let server_name = format!("macOS CoreAudio ({})", host.id().name());
    #[cfg(not(target_os = "macos"))]
    let server_name = format!("Windows WASAPI ({})", host.id().name());

    AudioDevicesSnapshot {
        input_devices,
        output_devices,
        virtual_devices_ready,
        server_name,
    }
}

pub fn list_app_streams() -> Vec<AppStreamInfo> {
    Vec::new()
}

pub fn move_app_stream(_stream_index: u32, _target_sink: &str) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    return Err("No macOS, direcione apps via BlackHole / Loopback ou Ajustes de Som.".into());
    #[cfg(not(target_os = "macos"))]
    Err("No Windows, direcione apps em Configurações > Sistema > Som > Mixer de Volume (ou VB-Cable).".into())
}

pub fn set_app_stream_volume(_stream_index: u32, _volume_pct: u32) -> Result<(), String> {
    Ok(())
}

pub fn set_app_stream_mute(_stream_index: u32, _mute: bool) -> Result<(), String> {
    Ok(())
}

pub fn set_system_default_sink(_sink_name: &str) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    return Err("No macOS, selecione a saída padrão em Ajustes do Sistema > Som.".into());
    #[cfg(not(target_os = "macos"))]
    Err("No Windows, selecione a saída padrão nas Configurações de Som do Windows.".into())
}

pub fn set_system_default_source(_source_name: &str) -> Result<(), String> {
    #[cfg(target_os = "macos")]
    return Err("No macOS, selecione o microfone padrão em Ajustes do Sistema > Som.".into());
    #[cfg(not(target_os = "macos"))]
    Err("No Windows, selecione o microfone padrão nas Configurações de Som do Windows.".into())
}
