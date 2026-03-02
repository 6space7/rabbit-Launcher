use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;
use tracing::info;

use super::LoaderVersion;
use crate::core::minecraft::version::VersionInfo;
use crate::utils::paths;

const QUILT_META_URL: &str = "https://meta.quiltmc.org/v3";

#[derive(Debug, Clone, Deserialize)]
pub struct QuiltLoaderEntry {
    pub loader: QuiltLoaderInfo,
}

#[derive(Debug, Clone, Deserialize)]
pub struct QuiltLoaderInfo {
    pub version: String,
}

/// Get available Quilt loader versions for a Minecraft version
pub async fn get_loader_versions(
    client: &Client,
    mc_version: &str,
) -> Result<Vec<LoaderVersion>> {
    let url = format!("{}/versions/loader/{}", QUILT_META_URL, mc_version);
    let entries: Vec<QuiltLoaderEntry> = client.get(&url).send().await?.json().await?;

    Ok(entries
        .into_iter()
        .map(|e| LoaderVersion {
            version: e.loader.version,
            stable: true, // Quilt doesn't distinguish stable/unstable in meta
        })
        .collect())
}

/// Check if Quilt supports a given Minecraft version
pub async fn supports_version(client: &Client, mc_version: &str) -> Result<bool> {
    let versions = get_loader_versions(client, mc_version).await?;
    Ok(!versions.is_empty())
}

/// Install Quilt loader
pub async fn install(
    client: &Client,
    mc_version: &str,
    loader_version: &str,
) -> Result<VersionInfo> {
    let url = format!(
        "{}/versions/loader/{}/{}/profile/json",
        QUILT_META_URL, mc_version, loader_version
    );

    info!("Downloading Quilt profile for {} / {}", mc_version, loader_version);
    let version_info: VersionInfo = client.get(&url).send().await?.json().await?;

    // Save the version JSON
    let version_dir = paths::versions_dir().join(&version_info.id);
    std::fs::create_dir_all(&version_dir)?;
    let json_path = version_dir.join(format!("{}.json", version_info.id));
    version_info.save_to_file(&json_path)?;

    info!("Quilt {} installed for MC {}", loader_version, mc_version);
    Ok(version_info)
}

/// Get the combined version ID for Quilt
pub fn version_id(mc_version: &str, loader_version: &str) -> String {
    format!("quilt-loader-{}-{}", loader_version, mc_version)
}
