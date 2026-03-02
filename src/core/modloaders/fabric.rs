use anyhow::Result;
use reqwest::Client;
use serde::Deserialize;
use tracing::info;

use super::LoaderVersion;
use crate::core::minecraft::version::VersionInfo;
use crate::utils::paths;

const FABRIC_META_URL: &str = "https://meta.fabricmc.net/v2";

#[derive(Debug, Clone, Deserialize)]
pub struct FabricLoaderEntry {
    pub loader: FabricLoaderInfo,
}

#[derive(Debug, Clone, Deserialize)]
pub struct FabricLoaderInfo {
    pub version: String,
    pub stable: bool,
}

/// Get available Fabric loader versions for a Minecraft version
pub async fn get_loader_versions(
    client: &Client,
    mc_version: &str,
) -> Result<Vec<LoaderVersion>> {
    let url = format!("{}/versions/loader/{}", FABRIC_META_URL, mc_version);
    let entries: Vec<FabricLoaderEntry> = client.get(&url).send().await?.json().await?;

    Ok(entries
        .into_iter()
        .map(|e| LoaderVersion {
            version: e.loader.version,
            stable: e.loader.stable,
        })
        .collect())
}

/// Check if Fabric supports a given Minecraft version
pub async fn supports_version(client: &Client, mc_version: &str) -> Result<bool> {
    let versions = get_loader_versions(client, mc_version).await?;
    Ok(!versions.is_empty())
}

/// Install Fabric loader - downloads the version JSON for the Fabric profile
pub async fn install(
    client: &Client,
    mc_version: &str,
    loader_version: &str,
) -> Result<VersionInfo> {
    let url = format!(
        "{}/versions/loader/{}/{}/profile/json",
        FABRIC_META_URL, mc_version, loader_version
    );

    info!("Downloading Fabric profile for {} / {}", mc_version, loader_version);
    let version_info: VersionInfo = client.get(&url).send().await?.json().await?;

    // Save the version JSON
    let version_dir = paths::versions_dir().join(&version_info.id);
    std::fs::create_dir_all(&version_dir)?;
    let json_path = version_dir.join(format!("{}.json", version_info.id));
    version_info.save_to_file(&json_path)?;

    info!("Fabric {} installed for MC {}", loader_version, mc_version);
    Ok(version_info)
}

/// Get the combined version ID for Fabric
pub fn version_id(mc_version: &str, loader_version: &str) -> String {
    format!("fabric-loader-{}-{}", loader_version, mc_version)
}
