use anyhow::Result;
use chrono::{DateTime, Utc};
use serde::{Deserialize, Serialize};
use std::path::PathBuf;
use tracing::info;

use crate::utils::paths;

/// The bundled Minecraft Rabbit resource pack (embedded in binary)
const BUNDLED_PACK_BYTES: &[u8] = include_bytes!("../../assets/minecraft-rabbit-pack.zip");
const BUNDLED_PACK_NAME: &str = "minecraft-rabbit-pack.zip";

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub enum ModLoader {
    Vanilla,
    Fabric,
    Forge,
    NeoForge,
    Quilt,
}

impl Default for ModLoader {
    fn default() -> Self {
        ModLoader::Vanilla
    }
}

impl std::fmt::Display for ModLoader {
    fn fmt(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result {
        match self {
            ModLoader::Vanilla => write!(f, "Vanilla"),
            ModLoader::Fabric => write!(f, "Fabric"),
            ModLoader::Forge => write!(f, "Forge"),
            ModLoader::NeoForge => write!(f, "NeoForge"),
            ModLoader::Quilt => write!(f, "Quilt"),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Instance {
    pub name: String,
    pub minecraft_version: String,
    pub mod_loader: ModLoader,
    pub mod_loader_version: Option<String>,
    pub memory_mb: Option<u32>,
    pub java_path: Option<PathBuf>,
    pub extra_jvm_args: Vec<String>,
    pub resolution: Option<(u32, u32)>,
    pub created_at: DateTime<Utc>,
    pub last_played: Option<DateTime<Utc>>,
    pub play_time_seconds: u64,
    /// Custom version JSON ID (for mod loaders)
    pub version_id: Option<String>,
    pub icon: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct InstanceList {
    pub instances: Vec<Instance>,
}

impl Default for InstanceList {
    fn default() -> Self {
        Self {
            instances: Vec::new(),
        }
    }
}

impl Instance {
    /// Get this instance's directory
    pub fn dir(&self) -> PathBuf {
        paths::instances_dir().join(sanitize_name(&self.name))
    }

    /// Get this instance's game directory (where .minecraft stuff goes)
    pub fn game_dir(&self) -> PathBuf {
        self.dir().join("minecraft")
    }

    /// Get this instance's mods directory
    pub fn mods_dir(&self) -> PathBuf {
        self.game_dir().join("mods")
    }

    /// Get this instance's resource packs directory
    pub fn resourcepacks_dir(&self) -> PathBuf {
        self.game_dir().join("resourcepacks")
    }

    /// Get this instance's saves directory
    pub fn saves_dir(&self) -> PathBuf {
        self.game_dir().join("saves")
    }

    /// Get this instance's config directory
    pub fn config_dir(&self) -> PathBuf {
        self.game_dir().join("config")
    }

    /// Get the natives directory for this instance
    pub fn natives_dir(&self) -> PathBuf {
        self.dir().join("natives")
    }

    /// Get the version ID to use for launching
    pub fn effective_version_id(&self) -> &str {
        self.version_id
            .as_deref()
            .unwrap_or(&self.minecraft_version)
    }

    /// Create instance directories
    pub fn create_dirs(&self) -> Result<()> {
        std::fs::create_dir_all(self.game_dir())?;
        std::fs::create_dir_all(self.mods_dir())?;
        std::fs::create_dir_all(self.resourcepacks_dir())?;
        std::fs::create_dir_all(self.saves_dir())?;
        std::fs::create_dir_all(self.config_dir())?;
        std::fs::create_dir_all(self.natives_dir())?;
        // Auto-install the bundled Minecraft Rabbit resource pack
        self.ensure_bundled_resource_pack()?;
        Ok(())
    }

    /// Ensure the bundled Minecraft Rabbit resource pack is installed and enabled.
    /// Called on instance creation and before every launch so existing instances get it too.
    pub fn ensure_bundled_resource_pack(&self) -> Result<()> {
        let pack_path = self.resourcepacks_dir().join(BUNDLED_PACK_NAME);

        // Write the pack file if missing or if the size differs (updated pack)
        let should_write = if pack_path.exists() {
            let existing_size = std::fs::metadata(&pack_path).map(|m| m.len()).unwrap_or(0);
            existing_size != BUNDLED_PACK_BYTES.len() as u64
        } else {
            true
        };

        if should_write {
            std::fs::create_dir_all(self.resourcepacks_dir())?;
            std::fs::write(&pack_path, BUNDLED_PACK_BYTES)?;
            info!("Installed bundled resource pack: {}", BUNDLED_PACK_NAME);
        }

        // Ensure the pack is enabled in options.txt
        self.enable_resource_pack_in_options(BUNDLED_PACK_NAME)?;

        Ok(())
    }

    /// Ensure a resource pack is listed in options.txt so Minecraft loads it automatically.
    /// Also adds it to incompatibleResourcePacks to suppress Minecraft's compatibility warning.
    /// If options.txt doesn't exist yet, creates it with the pack enabled.
    fn enable_resource_pack_in_options(&self, pack_name: &str) -> Result<()> {
        let options_path = self.game_dir().join("options.txt");
        let pack_entry = format!("file/{}", pack_name);

        if options_path.exists() {
            let content = std::fs::read_to_string(&options_path)?;
            let mut lines: Vec<String> = content.lines().map(|l| l.to_string()).collect();
            let mut found_resource = false;
            let mut found_incompatible = false;

            for line in lines.iter_mut() {
                if line.starts_with("resourcePacks:") {
                    if !line.contains(&pack_entry) {
                        let value = line.trim_start_matches("resourcePacks:").trim();
                        if value.starts_with('[') && value.ends_with(']') {
                            let inner = &value[1..value.len() - 1];
                            if inner.trim().is_empty() {
                                *line = format!("resourcePacks:[\"vanilla\",\"{}\"]", pack_entry);
                            } else {
                                let trimmed = inner.trim_end();
                                *line = format!("resourcePacks:[{},\"{}\"]", trimmed, pack_entry);
                            }
                        } else {
                            *line = format!("resourcePacks:[\"vanilla\",\"{}\"]", pack_entry);
                        }
                        info!("Enabled {} in options.txt resourcePacks", pack_name);
                    }
                    found_resource = true;
                } else if line.starts_with("incompatibleResourcePacks:") {
                    // Ensure our pack is listed here too so MC skips the compatibility warning
                    if !line.contains(&pack_entry) {
                        let value = line.trim_start_matches("incompatibleResourcePacks:").trim();
                        if value.starts_with('[') && value.ends_with(']') {
                            let inner = &value[1..value.len() - 1];
                            if inner.trim().is_empty() {
                                *line = format!("incompatibleResourcePacks:[\"{}\"]", pack_entry);
                            } else {
                                let trimmed = inner.trim_end();
                                *line = format!(
                                    "incompatibleResourcePacks:[{},\"{}\"]",
                                    trimmed, pack_entry
                                );
                            }
                        } else {
                            *line = format!("incompatibleResourcePacks:[\"{}\"]", pack_entry);
                        }
                        info!("Added {} to incompatibleResourcePacks", pack_name);
                    }
                    found_incompatible = true;
                }
            }

            if !found_resource {
                lines.push(format!("resourcePacks:[\"vanilla\",\"{}\"]", pack_entry));
                info!("Added resourcePacks entry for {}", pack_name);
            }
            if !found_incompatible {
                lines.push(format!("incompatibleResourcePacks:[\"{}\"]", pack_entry));
                info!("Added incompatibleResourcePacks entry for {}", pack_name);
            }

            std::fs::write(&options_path, lines.join("\n"))?;
        } else {
            // options.txt doesn't exist yet — create a minimal one with our pack enabled
            let content = format!(
                "resourcePacks:[\"vanilla\",\"{}\"]\nincompatibleResourcePacks:[\"{}\"]\n",
                pack_entry, pack_entry
            );
            std::fs::write(&options_path, content)?;
            info!("Created options.txt with {} enabled", pack_name);
        }

        Ok(())
    }

    /// List installed mods
    pub fn list_mods(&self) -> Vec<ModFile> {
        let mods_dir = self.mods_dir();
        if !mods_dir.exists() {
            return Vec::new();
        }

        let mut mods = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&mods_dir) {
            for entry in entries.flatten() {
                let path = entry.path();
                if path.extension().map(|e| e == "jar").unwrap_or(false) {
                    let filename = path
                        .file_name()
                        .map(|n| n.to_string_lossy().to_string())
                        .unwrap_or_default();
                    let enabled = !filename.ends_with(".disabled");
                    mods.push(ModFile {
                        filename: filename.trim_end_matches(".disabled").to_string(),
                        path,
                        enabled,
                        size: entry.metadata().map(|m| m.len()).unwrap_or(0),
                    });
                }
            }
        }

        mods.sort_by(|a, b| a.filename.to_lowercase().cmp(&b.filename.to_lowercase()));
        mods
    }

    /// List resource packs
    pub fn list_resource_packs(&self) -> Vec<String> {
        let dir = self.resourcepacks_dir();
        if !dir.exists() {
            return Vec::new();
        }

        let mut packs = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                let name = entry.file_name().to_string_lossy().to_string();
                if name.ends_with(".zip") || entry.path().is_dir() {
                    packs.push(name);
                }
            }
        }
        packs.sort();
        packs
    }

    /// List world saves
    pub fn list_worlds(&self) -> Vec<WorldInfo> {
        let dir = self.saves_dir();
        if !dir.exists() {
            return Vec::new();
        }

        let mut worlds = Vec::new();
        if let Ok(entries) = std::fs::read_dir(&dir) {
            for entry in entries.flatten() {
                if entry.path().is_dir() {
                    let level_dat = entry.path().join("level.dat");
                    if level_dat.exists() {
                        let name = entry.file_name().to_string_lossy().to_string();
                        let size = dir_size(&entry.path()).unwrap_or(0);
                        let modified = entry
                            .metadata()
                            .and_then(|m| m.modified())
                            .ok()
                            .map(|t| DateTime::<Utc>::from(t));
                        worlds.push(WorldInfo {
                            name,
                            path: entry.path(),
                            size,
                            last_modified: modified,
                        });
                    }
                }
            }
        }
        worlds.sort_by(|a, b| b.last_modified.cmp(&a.last_modified));
        worlds
    }
}

#[derive(Debug, Clone)]
pub struct ModFile {
    pub filename: String,
    pub path: PathBuf,
    pub enabled: bool,
    pub size: u64,
}

#[derive(Debug, Clone)]
pub struct WorldInfo {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub last_modified: Option<DateTime<Utc>>,
}

impl InstanceList {
    pub fn load() -> Result<Self> {
        let path = paths::data_dir().join("instances.json");
        if path.exists() {
            let data = std::fs::read_to_string(&path)?;
            let list: InstanceList = serde_json::from_str(&data)?;
            Ok(list)
        } else {
            Ok(InstanceList::default())
        }
    }

    pub fn save(&self) -> Result<()> {
        let path = paths::data_dir().join("instances.json");
        let data = serde_json::to_string_pretty(self)?;
        std::fs::write(&path, data)?;
        Ok(())
    }

    pub fn add(&mut self, instance: Instance) -> Result<()> {
        instance.create_dirs()?;
        self.instances.push(instance);
        self.save()?;
        Ok(())
    }

    pub fn remove(&mut self, name: &str) -> Result<()> {
        if let Some(idx) = self.instances.iter().position(|i| i.name == name) {
            let instance = self.instances.remove(idx);
            // Optionally remove instance directory
            let dir = instance.dir();
            if dir.exists() {
                std::fs::remove_dir_all(&dir)?;
            }
        }
        self.save()?;
        Ok(())
    }

    pub fn get(&self, name: &str) -> Option<&Instance> {
        self.instances.iter().find(|i| i.name == name)
    }

    pub fn get_mut(&mut self, name: &str) -> Option<&mut Instance> {
        self.instances.iter_mut().find(|i| i.name == name)
    }
}

/// Backup a world save
pub fn backup_world(instance: &Instance, world_name: &str) -> Result<PathBuf> {
    let world_path = instance.saves_dir().join(world_name);
    if !world_path.exists() {
        anyhow::bail!("World '{}' not found", world_name);
    }

    let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
    let backup_name = format!(
        "{}_{}_backup_{}.zip",
        sanitize_name(&instance.name),
        world_name,
        timestamp
    );
    let backup_path = paths::backups_dir().join(&backup_name);

    info!("Backing up world '{}' to {:?}", world_name, backup_path);

    let file = std::fs::File::create(&backup_path)?;
    let mut zip = zip::ZipWriter::new(file);
    let options = zip::write::SimpleFileOptions::default()
        .compression_method(zip::CompressionMethod::Deflated);

    add_dir_to_zip(&mut zip, &world_path, world_name, options)?;
    zip.finish()?;

    info!("Backup complete: {:?}", backup_path);
    Ok(backup_path)
}

/// Restore a world from backup
pub fn restore_world(instance: &Instance, backup_path: &PathBuf) -> Result<String> {
    let file = std::fs::File::open(backup_path)?;
    let mut archive = zip::ZipArchive::new(file)?;

    // Get the world name from the first entry
    let first_name = archive.by_index(0)?.name().to_string();
    let world_name = first_name
        .split('/')
        .next()
        .unwrap_or("restored_world")
        .to_string();

    let dest = instance.saves_dir().join(&world_name);
    if dest.exists() {
        // Rename existing
        let backup_dest = instance.saves_dir().join(format!("{}_old", world_name));
        std::fs::rename(&dest, &backup_dest)?;
    }

    info!("Restoring world '{}' from {:?}", world_name, backup_path);

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name().to_string();
        let out_path = instance.saves_dir().join(&name);

        if name.ends_with('/') {
            std::fs::create_dir_all(&out_path)?;
        } else {
            if let Some(parent) = out_path.parent() {
                std::fs::create_dir_all(parent)?;
            }
            let mut out_file = std::fs::File::create(&out_path)?;
            std::io::copy(&mut entry, &mut out_file)?;
        }
    }

    Ok(world_name)
}

fn sanitize_name(name: &str) -> String {
    name.chars()
        .map(|c| {
            if c.is_alphanumeric() || c == '-' || c == '_' {
                c
            } else {
                '_'
            }
        })
        .collect()
}

fn dir_size(path: &PathBuf) -> Result<u64> {
    let mut size = 0;
    if path.is_dir() {
        for entry in std::fs::read_dir(path)? {
            let entry = entry?;
            let metadata = entry.metadata()?;
            if metadata.is_dir() {
                size += dir_size(&entry.path())?;
            } else {
                size += metadata.len();
            }
        }
    }
    Ok(size)
}

fn add_dir_to_zip(
    zip: &mut zip::ZipWriter<std::fs::File>,
    dir: &PathBuf,
    prefix: &str,
    options: zip::write::SimpleFileOptions,
) -> Result<()> {
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let path = entry.path();
        let name = format!("{}/{}", prefix, entry.file_name().to_string_lossy());

        if path.is_dir() {
            zip.add_directory(&name, options)?;
            add_dir_to_zip(zip, &path, &name, options)?;
        } else {
            zip.start_file(&name, options)?;
            let data = std::fs::read(&path)?;
            std::io::Write::write_all(zip, &data)?;
        }
    }
    Ok(())
}
