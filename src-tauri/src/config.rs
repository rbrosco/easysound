use serde::{Deserialize, Serialize};
use std::fs;
use std::path::PathBuf;

// NOTE: `crate::state::MixerState` não é reutilizado aqui (config_dir é privado em
// presets.rs), então este módulo mantém sua própria resolução de diretório de config.

/// Cores de um tema customizado do EasySound Pro (paleta roxo/azul base).
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct ThemeColors {
    pub accent: String,
    pub accent_hover: String,
    pub bg_surface: String,
    pub bg_panel: String,
    pub bg_panel_strong: String,
    pub text: String,
    pub text_dim: String,
    pub border: String,
}

/// Preferências de aplicação persistidas (independente do estado do mixer).
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Inicia o app escondido, visível apenas na bandeja do sistema.
    #[serde(default)]
    pub start_in_tray: bool,
    /// Ao clicar em "X" da janela, esconde para a bandeja em vez de encerrar.
    #[serde(default = "default_minimize_to_tray")]
    pub minimize_to_tray: bool,
    /// Nome do tema pré-definido ativo ou "custom".
    #[serde(default = "default_theme_name")]
    pub theme: String,
    /// Cores customizadas quando theme == "custom".
    #[serde(default)]
    pub custom_theme: Option<ThemeColors>,
    /// Ativa atalhos globais do sistema (funcionam mesmo dentro de jogos/apps).
    #[serde(default = "default_global_hotkeys_enabled")]
    pub global_hotkeys_enabled: bool,
    /// Atalho global Push-to-Mute (Botão Tosse) — muta enquanto segurar.
    #[serde(default = "default_cough_shortcut")]
    pub cough_shortcut: String,
    /// Atalho global para alternar Mute do Microfone (IN 1).
    #[serde(default = "default_mic_mute_shortcut")]
    pub mic_mute_shortcut: String,
    /// Atalho global para alternar Mute do MASTER.
    #[serde(default = "default_master_mute_shortcut")]
    pub master_mute_shortcut: String,
    /// Canais de entrada (IN 1..5, VAIO, AUX, VAIO3, GAME) visíveis no Mixer (Modo Studio).
    #[serde(default = "default_enabled_strips")]
    pub enabled_strips: Vec<bool>,
    /// Barramentos de saída (A1..A5, B1..B3) visíveis no Mixer (Modo Studio).
    #[serde(default = "default_enabled_buses")]
    pub enabled_buses: Vec<bool>,
}

fn default_minimize_to_tray() -> bool {
    true
}

fn default_theme_name() -> String {
    "easysound-dark".to_string()
}

fn default_global_hotkeys_enabled() -> bool {
    true
}

fn default_cough_shortcut() -> String {
    "Ctrl+Shift+M".to_string()
}

fn default_mic_mute_shortcut() -> String {
    "Ctrl+Shift+F1".to_string()
}

fn default_master_mute_shortcut() -> String {
    "Ctrl+Shift+F2".to_string()
}

fn default_enabled_strips() -> Vec<bool> {
    // IN 1 (Mic), IN 2, VAIO (PC), AUX (Discord), VAIO3 (Web/Música), GAME (Jogos)
    vec![true, true, false, false, false, true, true, true, true]
}

fn default_enabled_buses() -> Vec<bool> {
    // A1 (Principal), A2 (Fones), B1 (Mic Virtual), B2 (OBS Mix)
    vec![true, true, false, false, false, true, true, false]
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            start_in_tray: false,
            minimize_to_tray: true,
            theme: default_theme_name(),
            custom_theme: None,
            global_hotkeys_enabled: default_global_hotkeys_enabled(),
            cough_shortcut: default_cough_shortcut(),
            mic_mute_shortcut: default_mic_mute_shortcut(),
            master_mute_shortcut: default_master_mute_shortcut(),
            enabled_strips: default_enabled_strips(),
            enabled_buses: default_enabled_buses(),
        }
    }
}

const APP_CONFIG_FILE: &str = "easysound_app_config.json";

fn config_dir() -> PathBuf {
    dirs::config_dir()
        .unwrap_or_else(|| PathBuf::from("/tmp"))
        .join("EasySound")
}

pub fn app_config_path() -> PathBuf {
    config_dir().join(APP_CONFIG_FILE)
}

pub fn load_app_config() -> AppConfig {
    let path = app_config_path();
    if let Ok(raw) = fs::read_to_string(&path) {
        if let Ok(cfg) = serde_json::from_str::<AppConfig>(&raw) {
            return cfg;
        }
    }
    AppConfig::default()
}

pub fn save_app_config(cfg: &AppConfig) -> Result<(), String> {
    let dir = config_dir();
    fs::create_dir_all(&dir).map_err(|e| format!("Failed to create config dir: {}", e))?;
    let json =
        serde_json::to_string_pretty(cfg).map_err(|e| format!("Failed to serialize config: {}", e))?;
    fs::write(app_config_path(), json).map_err(|e| format!("Failed to write config: {}", e))?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn roundtrip_default_config() {
        let cfg = AppConfig::default();
        let tmp_path = std::env::temp_dir().join("easysound_test_app_config.json");
        let json = serde_json::to_string_pretty(&cfg).expect("serialize config");
        fs::write(&tmp_path, &json).expect("write tmp config");
        let raw = fs::read_to_string(&tmp_path).expect("read tmp config");
        let loaded: AppConfig = serde_json::from_str(&raw).expect("deserialize config");
        assert_eq!(loaded.start_in_tray, cfg.start_in_tray);
        assert_eq!(loaded.minimize_to_tray, cfg.minimize_to_tray);
        assert_eq!(loaded.theme, cfg.theme);
        assert!(loaded.minimize_to_tray);
        let _ = fs::remove_file(&tmp_path);
    }
}
