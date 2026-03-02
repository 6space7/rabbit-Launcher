use anyhow::Result;
use chrono::{DateTime, Utc};
use std::path::{Path, PathBuf};
use tracing::info;

use crate::utils::paths;

/// Backup a world save to a zip file
pub fn backup_world(saves_dir: &Path, world_name: &str, instance_name: &str) -> Result<PathBuf> {
    let world_path = saves_dir.join(world_name);
    if !world_path.exists() {
        anyhow::bail!("World '{}' not found", world_name);
    }

    let timestamp = Utc::now().format("%Y%m%d_%H%M%S");
    let backup_name = format!("{}_{}_{}.zip", instance_name, world_name, timestamp);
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

/// Restore a world from a backup zip
pub fn restore_world(saves_dir: &Path, backup_path: &Path) -> Result<String> {
    let file = std::fs::File::open(backup_path)?;
    let mut archive = zip::ZipArchive::new(file)?;

    if archive.len() == 0 {
        anyhow::bail!("Backup archive is empty");
    }

    let first_name = archive.by_index(0)?.name().to_string();
    let world_name = first_name
        .split('/')
        .next()
        .unwrap_or("restored_world")
        .to_string();

    let dest = saves_dir.join(&world_name);

    // Back up existing world if present
    if dest.exists() {
        let backup_dest = saves_dir.join(format!("{}_pre_restore", world_name));
        if backup_dest.exists() {
            std::fs::remove_dir_all(&backup_dest)?;
        }
        std::fs::rename(&dest, &backup_dest)?;
    }

    info!("Restoring world '{}' from {:?}", world_name, backup_path);

    for i in 0..archive.len() {
        let mut entry = archive.by_index(i)?;
        let name = entry.name().to_string();
        let out_path = saves_dir.join(&name);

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

    info!("World '{}' restored successfully", world_name);
    Ok(world_name)
}

/// List available backups
pub fn list_backups() -> Vec<BackupInfo> {
    let dir = paths::backups_dir();
    let mut backups = Vec::new();

    if let Ok(entries) = std::fs::read_dir(&dir) {
        for entry in entries.flatten() {
            let path = entry.path();
            if path.extension().map(|e| e == "zip").unwrap_or(false) {
                let name = entry.file_name().to_string_lossy().to_string();
                let size = entry.metadata().map(|m| m.len()).unwrap_or(0);
                let created = entry
                    .metadata()
                    .and_then(|m| m.created())
                    .ok()
                    .map(|t| DateTime::<Utc>::from(t));

                backups.push(BackupInfo {
                    name,
                    path,
                    size,
                    created,
                });
            }
        }
    }

    backups.sort_by(|a, b| b.created.cmp(&a.created));
    backups
}

/// Delete a backup
pub fn delete_backup(backup_path: &Path) -> Result<()> {
    if backup_path.exists() {
        std::fs::remove_file(backup_path)?;
    }
    Ok(())
}

#[derive(Debug, Clone)]
pub struct BackupInfo {
    pub name: String,
    pub path: PathBuf,
    pub size: u64,
    pub created: Option<DateTime<Utc>>,
}

fn add_dir_to_zip(
    zip: &mut zip::ZipWriter<std::fs::File>,
    dir: &Path,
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
