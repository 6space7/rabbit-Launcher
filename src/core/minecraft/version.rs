use serde::{Deserialize, Serialize};
use anyhow::Result;
use reqwest::Client;
use tracing::info;

const VERSION_MANIFEST_URL: &str = "https://piston-meta.mojang.com/mc/game/version_manifest_v2.json";

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionManifest {
    pub latest: LatestVersion,
    pub versions: Vec<VersionEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LatestVersion {
    pub release: String,
    pub snapshot: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionEntry {
    pub id: String,
    #[serde(rename = "type")]
    pub version_type: String,
    pub url: String,
    pub time: String,
    pub release_time: String,
    #[serde(default)]
    pub sha1: String,
    #[serde(default)]
    pub compliance_level: i32,
}

/// Full version JSON (downloaded per-version)
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct VersionInfo {
    pub id: String,
    #[serde(rename = "type")]
    pub version_type: String,
    #[serde(default)]
    pub main_class: String,
    #[serde(default)]
    pub minecraft_arguments: Option<String>,
    #[serde(default)]
    pub arguments: Option<Arguments>,
    #[serde(default)]
    pub asset_index: Option<AssetIndexInfo>,
    #[serde(default)]
    pub assets: Option<String>,
    #[serde(default)]
    pub libraries: Vec<Library>,
    #[serde(default)]
    pub downloads: Option<VersionDownloads>,
    #[serde(default)]
    pub java_version: Option<JavaVersionInfo>,
    #[serde(default)]
    pub inherits_from: Option<String>,
    #[serde(default)]
    pub logging: Option<serde_json::Value>,
    #[serde(default)]
    pub release_time: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Arguments {
    #[serde(default)]
    pub game: Vec<serde_json::Value>,
    #[serde(default)]
    pub jvm: Vec<serde_json::Value>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AssetIndexInfo {
    pub id: String,
    pub sha1: String,
    pub size: u64,
    #[serde(rename = "totalSize")]
    pub total_size: u64,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct VersionDownloads {
    pub client: Option<DownloadEntry>,
    pub server: Option<DownloadEntry>,
    pub client_mappings: Option<DownloadEntry>,
    pub server_mappings: Option<DownloadEntry>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DownloadEntry {
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct JavaVersionInfo {
    pub component: String,
    #[serde(rename = "majorVersion")]
    pub major_version: u32,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Library {
    pub name: String,
    #[serde(default)]
    pub downloads: Option<LibraryDownloads>,
    #[serde(default)]
    pub url: Option<String>,
    #[serde(default)]
    pub rules: Option<Vec<Rule>>,
    #[serde(default)]
    pub natives: Option<std::collections::HashMap<String, String>>,
    #[serde(default)]
    pub extract: Option<ExtractRules>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryDownloads {
    pub artifact: Option<LibraryArtifact>,
    #[serde(default)]
    pub classifiers: Option<std::collections::HashMap<String, LibraryArtifact>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LibraryArtifact {
    pub path: String,
    pub sha1: String,
    pub size: u64,
    pub url: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Rule {
    pub action: String,
    #[serde(default)]
    pub os: Option<OsRule>,
    #[serde(default)]
    pub features: Option<std::collections::HashMap<String, bool>>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct OsRule {
    pub name: Option<String>,
    pub version: Option<String>,
    pub arch: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ExtractRules {
    #[serde(default)]
    pub exclude: Vec<String>,
}

impl VersionManifest {
    pub async fn fetch(client: &Client) -> Result<Self> {
        info!("Fetching version manifest...");
        let manifest: VersionManifest = client
            .get(VERSION_MANIFEST_URL)
            .send()
            .await?
            .json()
            .await?;
        info!("Found {} versions", manifest.versions.len());
        Ok(manifest)
    }

    pub fn get_version(&self, id: &str) -> Option<&VersionEntry> {
        self.versions.iter().find(|v| v.id == id)
    }

    pub fn releases(&self) -> Vec<&VersionEntry> {
        self.versions.iter().filter(|v| v.version_type == "release").collect()
    }

    pub fn snapshots(&self) -> Vec<&VersionEntry> {
        self.versions.iter().filter(|v| v.version_type == "snapshot").collect()
    }

    pub fn old_versions(&self) -> Vec<&VersionEntry> {
        self.versions
            .iter()
            .filter(|v| v.version_type == "old_beta" || v.version_type == "old_alpha")
            .collect()
    }
}

impl VersionInfo {
    pub async fn fetch(client: &Client, url: &str) -> Result<Self> {
        let info: VersionInfo = client.get(url).send().await?.json().await?;
        Ok(info)
    }

    pub fn load_from_file(path: &std::path::Path) -> Result<Self> {
        let data = std::fs::read_to_string(path)?;
        let info: VersionInfo = serde_json::from_str(&data)?;
        Ok(info)
    }

    pub fn save_to_file(&self, path: &std::path::Path) -> Result<()> {
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        let data = serde_json::to_string_pretty(self)?;
        std::fs::write(path, data)?;
        Ok(())
    }

    /// Merge inherited version info (for mod loaders that use `inheritsFrom`)
    pub fn merge_parent(&mut self, parent: &VersionInfo) {
        if self.main_class.is_empty() {
            self.main_class = parent.main_class.clone();
        }
        if self.minecraft_arguments.is_none() {
            self.minecraft_arguments = parent.minecraft_arguments.clone();
        }
        if self.arguments.is_none() {
            self.arguments = parent.arguments.clone();
        } else if let (Some(ref mut self_args), Some(ref parent_args)) = (&mut self.arguments, &parent.arguments) {
            // Prepend parent's JVM args
            let mut merged_jvm = parent_args.jvm.clone();
            merged_jvm.extend(self_args.jvm.clone());
            self_args.jvm = merged_jvm;
            // Prepend parent's game args
            let mut merged_game = parent_args.game.clone();
            merged_game.extend(self_args.game.clone());
            self_args.game = merged_game;
        }
        if self.asset_index.is_none() {
            self.asset_index = parent.asset_index.clone();
        }
        if self.assets.is_none() {
            self.assets = parent.assets.clone();
        }
        if self.downloads.is_none() {
            self.downloads = parent.downloads.clone();
        }
        if self.java_version.is_none() {
            self.java_version = parent.java_version.clone();
        }

        // Merge libraries: parent first, then self's (mod loader overrides)
        let mut merged_libs = parent.libraries.clone();
        merged_libs.extend(self.libraries.clone());
        self.libraries = merged_libs;
    }

    /// Get the required Java major version
    pub fn required_java_version(&self) -> u32 {
        self.java_version
            .as_ref()
            .map(|j| j.major_version)
            .unwrap_or(8)
    }
}
