use anyhow::Result;
use std::path::Path;
use tracing::info;

/// Install a resource pack from a file path
pub fn install_resource_pack(resourcepacks_dir: &Path, source_path: &Path) -> Result<String> {
    std::fs::create_dir_all(resourcepacks_dir)?;

    let filename = source_path
        .file_name()
        .ok_or_else(|| anyhow::anyhow!("Invalid file path"))?;

    let dest = resourcepacks_dir.join(filename);
    std::fs::copy(source_path, &dest)?;

    let name = filename.to_string_lossy().to_string();
    info!("Installed resource pack: {}", name);
    Ok(name)
}

/// Remove a resource pack
pub fn remove_resource_pack(resourcepacks_dir: &Path, name: &str) -> Result<()> {
    let path = resourcepacks_dir.join(name);
    if path.exists() {
        if path.is_dir() {
            std::fs::remove_dir_all(&path)?;
        } else {
            std::fs::remove_file(&path)?;
        }
        info!("Removed resource pack: {}", name);
    }
    Ok(())
}

/// List all resource packs in a directory
pub fn list_resource_packs(resourcepacks_dir: &Path) -> Vec<ResourcePackInfo> {
    let mut packs = Vec::new();
    if !resourcepacks_dir.exists() {
        return packs;
    }

    if let Ok(entries) = std::fs::read_dir(resourcepacks_dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            let name = entry.file_name().to_string_lossy().to_string();

            if name.starts_with('.') {
                continue;
            }

            let is_valid = if path.is_dir() {
                path.join("pack.mcmeta").exists()
            } else {
                name.ends_with(".zip")
            };

            if is_valid {
                let size = if path.is_dir() {
                    dir_size(&path).unwrap_or(0)
                } else {
                    entry.metadata().map(|m| m.len()).unwrap_or(0)
                };

                packs.push(ResourcePackInfo {
                    name,
                    path,
                    size,
                    is_directory: entry.path().is_dir(),
                });
            }
        }
    }

    packs.sort_by(|a, b| a.name.to_lowercase().cmp(&b.name.to_lowercase()));
    packs
}

#[derive(Debug, Clone)]
pub struct ResourcePackInfo {
    pub name: String,
    pub path: std::path::PathBuf,
    pub size: u64,
    pub is_directory: bool,
}

fn dir_size(path: &Path) -> Result<u64> {
    let mut size = 0;
    for entry in std::fs::read_dir(path)? {
        let entry = entry?;
        let meta = entry.metadata()?;
        if meta.is_dir() {
            size += dir_size(&entry.path())?;
        } else {
            size += meta.len();
        }
    }
    Ok(size)
}
