use std::path::PathBuf;

/// Get the main data directory for Minecraft Rabbit
pub fn data_dir() -> PathBuf {
    let dir = dirs::data_dir()
        .unwrap_or_else(|| PathBuf::from("."))
        .join("minecraft-rabbit");
    std::fs::create_dir_all(&dir).ok();
    dir
}

/// Get the instances directory
pub fn instances_dir() -> PathBuf {
    let dir = data_dir().join("instances");
    std::fs::create_dir_all(&dir).ok();
    dir
}

/// Get the shared assets directory (Minecraft assets)
pub fn assets_dir() -> PathBuf {
    let dir = data_dir().join("assets");
    std::fs::create_dir_all(&dir).ok();
    dir
}

/// Get the shared libraries directory
pub fn libraries_dir() -> PathBuf {
    let dir = data_dir().join("libraries");
    std::fs::create_dir_all(&dir).ok();
    dir
}

/// Get the versions directory (version JARs + JSONs)
pub fn versions_dir() -> PathBuf {
    let dir = data_dir().join("versions");
    std::fs::create_dir_all(&dir).ok();
    dir
}

/// Get the Java runtimes directory
pub fn java_dir() -> PathBuf {
    let dir = data_dir().join("java");
    std::fs::create_dir_all(&dir).ok();
    dir
}

/// Get the accounts file path
pub fn accounts_file() -> PathBuf {
    data_dir().join("accounts.json")
}

/// Get the config file path
pub fn config_file() -> PathBuf {
    data_dir().join("config.json")
}

/// Get the backups directory
pub fn backups_dir() -> PathBuf {
    let dir = data_dir().join("backups");
    std::fs::create_dir_all(&dir).ok();
    dir
}

/// Get the mod cache directory
pub fn mod_cache_dir() -> PathBuf {
    let dir = data_dir().join("mod_cache");
    std::fs::create_dir_all(&dir).ok();
    dir
}

/// Get the default Minecraft directory for the current OS
pub fn default_minecraft_dir() -> PathBuf {
    #[cfg(target_os = "windows")]
    {
        dirs::data_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".minecraft")
    }
    #[cfg(target_os = "macos")]
    {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join("Library/Application Support/minecraft")
    }
    #[cfg(target_os = "linux")]
    {
        dirs::home_dir()
            .unwrap_or_else(|| PathBuf::from("."))
            .join(".minecraft")
    }
}

/// Get the current OS name for Minecraft rules
pub fn os_name() -> &'static str {
    #[cfg(target_os = "windows")]
    {
        "windows"
    }
    #[cfg(target_os = "macos")]
    {
        "osx"
    }
    #[cfg(target_os = "linux")]
    {
        "linux"
    }
}

/// Get the current arch for Minecraft rules
pub fn os_arch() -> &'static str {
    #[cfg(target_arch = "x86_64")]
    {
        "x86_64"
    }
    #[cfg(target_arch = "x86")]
    {
        "x86"
    }
    #[cfg(target_arch = "aarch64")]
    {
        "aarch64"
    }
    #[cfg(not(any(target_arch = "x86_64", target_arch = "x86", target_arch = "aarch64")))]
    {
        "unknown"
    }
}
