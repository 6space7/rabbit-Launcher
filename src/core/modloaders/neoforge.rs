use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;
use std::path::PathBuf;
use tracing::info;

use super::LoaderVersion;
use crate::core::minecraft::version::VersionInfo;
use crate::utils::paths;

const NEOFORGE_MAVEN_URL: &str = "https://maven.neoforged.net/releases";

#[derive(Debug, Deserialize)]
pub struct NeoForgeMavenMeta {
    pub versioning: NeoForgeVersioning,
}

#[derive(Debug, Deserialize)]
pub struct NeoForgeVersioning {
    pub versions: NeoForgeVersionList,
}

#[derive(Debug, Deserialize)]
pub struct NeoForgeVersionList {
    pub version: Vec<String>,
}

/// Get available NeoForge versions for a Minecraft version
pub async fn get_loader_versions(
    client: &Client,
    mc_version: &str,
) -> Result<Vec<LoaderVersion>> {
    let url = format!(
        "{}/net/neoforged/neoforge/maven-metadata.xml",
        NEOFORGE_MAVEN_URL
    );

    let text = client.get(&url).send().await?.text().await?;

    let mut versions = Vec::new();

    // NeoForge version format: MC_MAJOR.MC_MINOR.PATCH (e.g., 20.4.167 for MC 1.20.4)
    // or newer: MC_VERSION-NEOFORGE_VERSION
    let _mc_parts: Vec<&str> = mc_version.split('.').collect();

    for line in text.lines() {
        let line = line.trim();
        if line.starts_with("<version>") && line.ends_with("</version>") {
            let ver = line
                .trim_start_matches("<version>")
                .trim_end_matches("</version>");

            // Check if this NeoForge version matches the MC version
            if matches_mc_version(ver, mc_version) {
                versions.push(LoaderVersion {
                    version: ver.to_string(),
                    stable: !ver.contains("beta") && !ver.contains("alpha"),
                });
            }
        }
    }

    versions.reverse();
    Ok(versions)
}

fn matches_mc_version(neoforge_ver: &str, mc_version: &str) -> bool {
    let mc_parts: Vec<&str> = mc_version.split('.').collect();
    if mc_parts.len() < 2 {
        return false;
    }

    // For MC 1.20.x, NeoForge versions start with 20.x
    // For MC 1.21.x, NeoForge versions start with 21.x
    let mc_minor: u32 = mc_parts[1].parse().unwrap_or(0);
    let mc_patch: u32 = if mc_parts.len() > 2 { mc_parts[2].parse().unwrap_or(0) } else { 0 };

    let nf_parts: Vec<&str> = neoforge_ver.split('.').collect();
    if nf_parts.is_empty() {
        return false;
    }

    let nf_major: u32 = nf_parts[0].parse().unwrap_or(0);
    let nf_minor: u32 = if nf_parts.len() > 1 {
        nf_parts[1].parse().unwrap_or(0)
    } else {
        0
    };

    nf_major == mc_minor && nf_minor == mc_patch
}

/// Install NeoForge
pub async fn install(
    client: &Client,
    mc_version: &str,
    neoforge_version: &str,
    java_path: &PathBuf,
) -> Result<VersionInfo> {
    let installer_url = format!(
        "{}/net/neoforged/neoforge/{}/neoforge-{}-installer.jar",
        NEOFORGE_MAVEN_URL, neoforge_version, neoforge_version
    );

    info!("Downloading NeoForge installer for {}...", neoforge_version);

    let temp_dir = paths::data_dir().join("temp");
    std::fs::create_dir_all(&temp_dir)?;
    let installer_path = temp_dir.join(format!("neoforge-{}-installer.jar", neoforge_version));

    let response = client.get(&installer_url).send().await?;
    if !response.status().is_success() {
        anyhow::bail!("Failed to download NeoForge installer: HTTP {}", response.status());
    }
    let bytes = response.bytes().await?;
    std::fs::write(&installer_path, &bytes)?;

    info!("Running NeoForge installer...");

    let _output = std::process::Command::new(java_path)
        .arg("-jar")
        .arg(&installer_path)
        .arg("--installClient")
        .arg(paths::data_dir().to_string_lossy().to_string())
        .output()?;

    // Try to find the version JSON
    let version_id = format!("neoforge-{}", neoforge_version);
    let json_path = paths::versions_dir()
        .join(&version_id)
        .join(format!("{}.json", version_id));

    let actual_path = if json_path.exists() {
        json_path
    } else {
        create_neoforge_profile(client, mc_version, neoforge_version, &installer_path).await?
    };

    let version_info = VersionInfo::load_from_file(&actual_path)?;

    std::fs::remove_file(&installer_path).ok();

    info!("NeoForge {} installed for MC {}", neoforge_version, mc_version);
    Ok(version_info)
}

async fn create_neoforge_profile(
    _client: &Client,
    mc_version: &str,
    neoforge_version: &str,
    installer_path: &PathBuf,
) -> Result<PathBuf> {
    let file = std::fs::File::open(installer_path)?;
    let mut archive = zip::ZipArchive::new(file)?;

    let profile_names = ["version.json", "install_profile.json"];

    for name in &profile_names {
        if let Ok(mut entry) = archive.by_name(name) {
            let mut content = String::new();
            std::io::Read::read_to_string(&mut entry, &mut content)?;

            let version_id = format!("neoforge-{}", neoforge_version);
            let version_dir = paths::versions_dir().join(&version_id);
            std::fs::create_dir_all(&version_dir)?;
            let json_path = version_dir.join(format!("{}.json", version_id));

            if let Ok(mut json) = serde_json::from_str::<serde_json::Value>(&content) {
                json["id"] = serde_json::Value::String(version_id.clone());
                if json.get("inheritsFrom").is_none() {
                    json["inheritsFrom"] = serde_json::Value::String(mc_version.to_string());
                }
                let modified = serde_json::to_string_pretty(&json)?;
                std::fs::write(&json_path, modified)?;
            } else {
                std::fs::write(&json_path, content)?;
            }

            return Ok(json_path);
        }
    }

    anyhow::bail!("Could not find version profile in NeoForge installer")
}

pub fn version_id(_mc_version: &str, neoforge_version: &str) -> String {
    format!("neoforge-{}", neoforge_version)
}
