use std::collections::HashMap;
use std::path::{Path, PathBuf};

use anyhow::{Context, Result};
use serde::Deserialize;

#[derive(Debug, Deserialize)]
pub struct Config {
    pub general: GeneralConfig,
    pub rotate: RotateConfig,
    pub backup: HashMap<String, Vec<String>>,
}

#[derive(Debug, Deserialize)]
pub struct GeneralConfig {
    pub output: String,
}

#[derive(Debug, Deserialize)]
pub struct RotateConfig {
    pub maxage: u64,
    pub minrotate: u32,
}

pub fn load_config(config_path: &Path) -> Result<(Config, PathBuf)> {
    let content = std::fs::read_to_string(config_path)
        .with_context(|| format!("設定ファイルが見つかりません: {}", config_path.display()))?;

    let config: Config = toml::from_str(&content).with_context(|| {
        format!(
            "設定ファイルのパースに失敗しました: {}",
            config_path.display()
        )
    })?;

    let config_dir = config_path
        .canonicalize()
        .unwrap_or_else(|_| config_path.to_path_buf())
        .parent()
        .unwrap_or(Path::new("."))
        .to_path_buf();

    let output_path = if Path::new(&config.general.output).is_absolute() {
        PathBuf::from(&config.general.output)
    } else {
        config_dir.join(&config.general.output)
    };

    Ok((config, output_path))
}
