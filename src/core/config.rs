use crate::utils::paths;
use anyhow::Result;
use serde::{Deserialize, Serialize};
use std::path::PathBuf;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AppConfig {
    /// Default JVM memory allocation in MB
    pub default_memory_mb: u32,
    /// Custom JVM arguments
    pub default_jvm_args: Vec<String>,
    /// Custom Java path (None = auto-detect)
    pub java_path: Option<PathBuf>,
    /// CurseForge API key
    pub curseforge_api_key: Option<String>,
    /// Close launcher when game starts
    pub close_on_launch: bool,
    /// Check for mod updates on launch
    pub check_mod_updates: bool,
    /// Concurrent download limit
    pub max_concurrent_downloads: usize,
    /// Theme (dark/light)
    pub theme: ThemeChoice,
    /// Last selected account UUID
    pub last_account: Option<String>,
    /// Window width
    pub window_width: f32,
    /// Window height
    pub window_height: f32,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ThemeChoice {
    Dark,
    Light,
}

impl Default for AppConfig {
    fn default() -> Self {
        Self {
            default_memory_mb: 2048,
            default_jvm_args: vec![
                "-XX:+UseG1GC".into(),
                "-XX:+ParallelRefProcEnabled".into(),
                "-XX:MaxGCPauseMillis=200".into(),
                "-XX:+UnlockExperimentalVMOptions".into(),
                "-XX:+DisableExplicitGC".into(),
                "-XX:G1NewSizePercent=30".into(),
                "-XX:G1MaxNewSizePercent=40".into(),
                "-XX:G1HeapRegionSize=8M".into(),
                "-XX:G1ReservePercent=20".into(),
                "-XX:G1HeapWastePercent=5".into(),
                "-XX:G1MixedGCCountTarget=4".into(),
                "-XX:InitiatingHeapOccupancyPercent=15".into(),
                "-XX:G1MixedGCLiveThresholdPercent=90".into(),
                "-XX:G1RSetUpdatingPauseTimePercent=5".into(),
                "-XX:SurvivorRatio=32".into(),
                "-XX:+PerfDisableSharedMem".into(),
                "-XX:MaxTenuringThreshold=1".into(),
            ],
            java_path: None,
            curseforge_api_key: None,
            close_on_launch: false,
            check_mod_updates: true,
            max_concurrent_downloads: 10,
            theme: ThemeChoice::Dark,
            last_account: None,
            window_width: 1100.0,
            window_height: 700.0,
        }
    }
}

impl AppConfig {
    pub fn load() -> Result<Self> {
        let path = paths::config_file();
        if path.exists() {
            let data = std::fs::read_to_string(&path)?;
            let config: AppConfig = serde_json::from_str(&data)?;
            Ok(config)
        } else {
            let config = AppConfig::default();
            config.save()?;
            Ok(config)
        }
    }

    pub fn save(&self) -> Result<()> {
        let path = paths::config_file();
        let data = serde_json::to_string_pretty(self)?;
        std::fs::write(&path, data)?;
        Ok(())
    }
}
