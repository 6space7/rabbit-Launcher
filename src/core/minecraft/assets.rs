use serde::{Deserialize, Serialize};
use anyhow::Result;
use reqwest::Client;
use std::collections::HashMap;
use std::path::Path;
use tracing::info;

use crate::core::download::DownloadItem;
use crate::utils::paths;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetIndex {
    pub objects: HashMap<String, AssetObject>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetObject {
    pub hash: String,
    pub size: u64,
}

impl AssetIndex {
    pub async fn fetch(client: &Client, url: &str) -> Result<Self> {
        let index: AssetIndex = client.get(url).send().await?.json().await?;
        Ok(index)
    }

    pub fn load_from_file(path: &Path) -> Result<Self> {
        let data = std::fs::read_to_string(path)?;
        let index: AssetIndex = serde_json::from_str(&data)?;
        Ok(index)
    }

    /// Generate download items for all assets
    pub fn to_download_items(&self) -> Vec<DownloadItem> {
        let assets_dir = paths::assets_dir();

        self.objects
            .iter()
            .map(|(name, obj)| {
                let prefix = &obj.hash[..2];
                let url = format!(
                    "https://resources.download.minecraft.net/{}/{}",
                    prefix, obj.hash
                );
                let path = assets_dir.join("objects").join(prefix).join(&obj.hash);

                DownloadItem {
                    url,
                    path,
                    sha1: Some(obj.hash.clone()),
                    size: Some(obj.size),
                    display_name: name.clone(),
                }
            })
            .collect()
    }
}

/// Download and save asset index JSON
pub async fn download_asset_index(
    client: &Client,
    id: &str,
    url: &str,
    sha1: &str,
) -> Result<AssetIndex> {
    let index_path = paths::assets_dir().join("indexes").join(format!("{}.json", id));

    // Check cache
    if index_path.exists() {
        if let Ok(true) = crate::utils::hash::verify_sha1(&index_path, sha1) {
            info!("Asset index {} already cached", id);
            return AssetIndex::load_from_file(&index_path);
        }
    }

    info!("Downloading asset index {}...", id);
    let index = AssetIndex::fetch(client, url).await?;

    // Save to disk
    if let Some(parent) = index_path.parent() {
        std::fs::create_dir_all(parent)?;
    }
    let data = serde_json::to_string_pretty(&index)?;
    std::fs::write(&index_path, data)?;

    Ok(index)
}
