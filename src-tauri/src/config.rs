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
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppConfig {
    /// Inicia o app escondido, visível apenas na bandeja do sistema.
    pub start_in_tray: bool,
    /// Ao clicar em "X" da janela, esconde para a bandeja em vez de encerrar.
    pub minimize_to_tray: bool,
    /// Nome do tema pré-definido ativo ou "custom".
    pub theme: String,
    /// Cores customizadas quando theme == "custom".
    pub custom_theme: Option<ThemeColors>,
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
    AppConfig {
        start_in_tray: false,
        minimize_to_tray: true,
        theme: "easysound-dark".to_string(),
        custom_theme: None,
    }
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
        let path = app_config_path();
        let _ = save_app_config(&cfg);
        let loaded = load_app_config();
        assert_eq!(loaded.start_in_tray, cfg.start_in_tray);
        assert_eq!(loaded.minimize_to_tray, cfg.minimize_to_tray);
        assert_eq!(loaded.theme, cfg.theme);
        let _ = fs::remove_file(path);
    }
}
