use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;
use std::path::PathBuf;
use tracing::info;

use super::LoaderVersion;
use crate::core::minecraft::version::VersionInfo;
use crate::utils::paths;

const FORGE_MAVEN_URL: &str = "https://files.minecraftforge.net/maven";
const FORGE_PROMOTIONS_URL: &str = "https://files.minecraftforge.net/maven/net/minecraftforge/forge/promotions_slim.json";

#[derive(Debug, Deserialize)]
pub struct ForgePromotions {
    pub promos: std::collections::HashMap<String, String>,
}

/// Get available Forge versions for a Minecraft version
pub async fn get_loader_versions(
    client: &Client,
    mc_version: &str,
) -> Result<Vec<LoaderVersion>> {
    // Try to get versions from the Forge Maven metadata
    let url = format!(
        "{}/net/minecraftforge/forge/maven-metadata.xml",
        FORGE_MAVEN_URL
    );

    let text = client.get(&url).send().await?.text().await?;

    let mut versions = Vec::new();
    let prefix = format!("{}-", mc_version);

    // Parse XML simply - look for <version> tags
    for line in text.lines() {
        let line = line.trim();
        if line.starts_with("<version>") && line.ends_with("</version>") {
            let ver = line
                .trim_start_matches("<version>")
                .trim_end_matches("</version>");
            if ver.starts_with(&prefix) {
                let forge_ver = ver.trim_start_matches(&prefix).to_string();
                versions.push(LoaderVersion {
                    version: forge_ver,
                    stable: true,
                });
            }
        }
    }

    // Get promoted versions (recommended/latest)
    if let Ok(promos) = get_promotions(client).await {
        let recommended_key = format!("{}-recommended", mc_version);
        let _latest_key = format!("{}-latest", mc_version);

        if let Some(rec) = promos.promos.get(&recommended_key) {
            // Mark the recommended version
            for v in &mut versions {
                if v.version == *rec {
                    v.stable = true;
                }
            }
        }
    }

    // Reverse so newest is first
    versions.reverse();

    // Deduplicate
    versions.dedup_by(|a, b| a.version == b.version);

    Ok(versions)
}

async fn get_promotions(client: &Client) -> Result<ForgePromotions> {
    let promos: ForgePromotions = client
        .get(FORGE_PROMOTIONS_URL)
        .send()
        .await?
        .json()
        .await?;
    Ok(promos)
}

/// Install Forge by downloading the installer and running it
pub async fn install(
    client: &Client,
    mc_version: &str,
    forge_version: &str,
    java_path: &PathBuf,
) -> Result<VersionInfo> {
    let full_version = format!("{}-{}", mc_version, forge_version);
    let installer_url = format!(
        "{}/net/minecraftforge/forge/{}/forge-{}-installer.jar",
        FORGE_MAVEN_URL, full_version, full_version
    );

    info!("Downloading Forge installer for {}...", full_version);

    // Download installer to temp
    let temp_dir = paths::data_dir().join("temp");
    std::fs::create_dir_all(&temp_dir)?;
    let installer_path = temp_dir.join(format!("forge-{}-installer.jar", full_version));

    let response = client.get(&installer_url).send().await?;
    if !response.status().is_success() {
        anyhow::bail!("Failed to download Forge installer: HTTP {}", response.status());
    }
    let bytes = response.bytes().await?;
    std::fs::write(&installer_path, &bytes)?;

    info!("Running Forge installer...");

    // Run the installer in --installClient mode
    let output = std::process::Command::new(java_path)
        .arg("-jar")
        .arg(&installer_path)
        .arg("--installClient")
        .arg(paths::data_dir().to_string_lossy().to_string())
        .output()?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        let stdout = String::from_utf8_lossy(&output.stdout);
        info!("Forge installer stdout: {}", stdout);
        info!("Forge installer stderr: {}", stderr);

        // Forge installer may succeed with non-zero exit code in headless mode
        // Try to find the version JSON anyway
    }

    // Try to find the generated version JSON
    let version_id = format!("{}-forge-{}", mc_version, forge_version);
    let alt_version_id = format!("{}-forge-{}", mc_version, full_version);

    let json_path = paths::versions_dir()
        .join(&version_id)
        .join(format!("{}.json", version_id));

    let alt_json_path = paths::versions_dir()
        .join(&alt_version_id)
        .join(format!("{}.json", alt_version_id));

    let actual_path = if json_path.exists() {
        json_path
    } else if alt_json_path.exists() {
        alt_json_path
    } else {
        // Try to manually create a version profile from the installer
        create_forge_profile(client, mc_version, forge_version, &installer_path).await?
    };

    let version_info = VersionInfo::load_from_file(&actual_path)?;

    // Clean up
    std::fs::remove_file(&installer_path).ok();

    info!("Forge {} installed for MC {}", forge_version, mc_version);
    Ok(version_info)
}

/// Try to extract version info from the Forge installer JAR
async fn create_forge_profile(
    _client: &Client,
    mc_version: &str,
    forge_version: &str,
    installer_path: &PathBuf,
) -> Result<PathBuf> {
    let file = std::fs::File::open(installer_path)?;
    let mut archive = zip::ZipArchive::new(file)?;

    // Look for version.json or install_profile.json inside the JAR
    let profile_names = ["version.json", "install_profile.json"];

    for name in &profile_names {
        if let Ok(mut entry) = archive.by_name(name) {
            let mut content = String::new();
            std::io::Read::read_to_string(&mut entry, &mut content)?;

            let version_id = format!("{}-forge-{}", mc_version, forge_version);
            let version_dir = paths::versions_dir().join(&version_id);
            std::fs::create_dir_all(&version_dir)?;
            let json_path = version_dir.join(format!("{}.json", version_id));

            // Modify the JSON to set the correct ID and inheritsFrom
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

    anyhow::bail!("Could not find version profile in Forge installer")
}

/// Get the combined version ID for Forge
pub fn version_id(mc_version: &str, forge_version: &str) -> String {
    format!("{}-forge-{}", mc_version, forge_version)
}
